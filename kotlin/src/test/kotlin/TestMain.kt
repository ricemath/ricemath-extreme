import com.ricemath.extreme.ExtremeException
import com.ricemath.extreme.Measured
import com.ricemath.extreme.kotlin.Extreme
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

/** Tests of the Kotlin package. Run: TestMain coverage|replay|errors|page [stream file]. */
object TestMain {
    private class Fn(val name: String, val method: Method, val inputs: List<String>)

    private val HEADERS = listOf("capi/include/ricemath_extreme.h", "capi/include/ricemath_extreme_uncertain.h")
    private val DECLARATION = Regex("(?:int32_t |const char \\*)rm_extreme_(\\w+)\\(([^;]+)\\);")
    private val MEASURED = Measured::class.java

    private fun check(condition: Boolean, message: String) {
        if (!condition) throw AssertionError(message)
    }

    private fun camel(name: String): String {
        val parts = name.split("_")
        return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
    }

    private fun methods(): List<Method> =
        Extreme::class.java.methods.filter { it.declaringClass == Extreme::class.java && !it.isSynthetic }

    private fun notHere(): Map<String, String> {
        val rows = mutableMapOf<String, String>()
        for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))) {
            if (line.isBlank()) continue
            val cells = line.split("\t")
            check(cells.size == 2 && cells[1].isNotBlank(), "not-in-this-package.tsv needs a reason: $line")
            rows[cells[0].removePrefix("rm_extreme_")] = cells[1]
        }
        return rows
    }

    // Given the C headers, when each function is looked up, then a wrapper or a line of the list exists.
    private fun coverage(): Map<String, Fn> {
        val declared = mutableListOf<Pair<String, String>>()
        for (header in HEADERS) {
            for (m in DECLARATION.findAll(Files.readString(Path.of(header)))) {
                declared.add(m.groupValues[1] to m.groupValues[2])
            }
        }
        check(declared.isNotEmpty(), "no function found in the C headers")
        val listed = notHere()
        val all = declared.map { it.first }.toSet()
        for (name in listed.keys) check(name in all, "line of not-in-this-package.tsv names no C function: $name")
        val found = mutableMapOf<String, Fn>()
        val missing = mutableListOf<String>()
        for ((name, args) in declared) {
            val fn = wrapper(name, args)
            if (fn != null) found[name] = fn else if (name !in listed) missing.add(name)
        }
        check(missing.isEmpty(), "no wrapper and no line in kotlin/not-in-this-package.tsv for: $missing")
        println("Kotlin header coverage: ${declared.size} C functions, ${listed.size} listed as not in this package")
        return found
    }

    private fun wrapper(name: String, args: String): Fn? {
        val narrow = "_f32" in name
        var base = name.replace("_f32", "")
        val measured = base.endsWith("_u")
        val propagate = base.endsWith("_propagate")
        if (measured || propagate) base = base.substringBeforeLast("_")
        val target = camel(base) + if (propagate) "Propagate" else ""
        if ((measured || propagate) && narrow) return null
        val candidates = methods().filter { it.name == target }
        if (measured) {
            return candidates.firstOrNull { it.parameterTypes.firstOrNull() == MEASURED }?.let { Fn(base, it, emptyList()) }
        }
        if (propagate) return candidates.firstOrNull()?.let { Fn(base, it, emptyList()) }
        val inputs = mutableListOf<String>()
        val types = mutableListOf<Class<*>>()
        if (base !in listOf("version", "error_kind", "error_kind_name")) {
            for (argument in args.split(", ")) {
                val field = Regex("(.+?)([a-z_][a-z_0-9]*)$").matchEntire(argument) ?: error(argument)
                val type = field.groupValues[1].trim()
                val fieldName = field.groupValues[2]
                if (fieldName.startsWith("out") || fieldName == "detail" || fieldName == "data_len") continue
                inputs.add(fieldName)
                types.add(
                    when {
                        type == "size_t" -> Long::class.javaPrimitiveType!!
                        "*" in type -> if (narrow) FloatArray::class.java else DoubleArray::class.java
                        narrow -> Float::class.javaPrimitiveType!!
                        else -> Double::class.javaPrimitiveType!!
                    },
                )
            }
        } else if (base != "version") {
            types.add(Int::class.javaPrimitiveType!!)
        }
        return candidates.firstOrNull { it.parameterTypes.toList() == types }?.let { Fn(base, it, inputs) }
    }

    private fun decode(text: String): DoubleArray =
        if (text.isEmpty()) DoubleArray(0) else text.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()

    private fun array(values: DoubleArray, narrow: Boolean): Any =
        if (narrow) FloatArray(values.size) { values[it].toFloat() } else values

    private fun arguments(fn: Fn, values: DoubleArray, narrow: Boolean): Array<Any?> {
        val args = arrayOfNulls<Any>(fn.inputs.size)
        var offset = 0
        for ((i, name) in fn.inputs.withIndex()) {
            if (name == "data") continue
            if (name == "cov") {
                args[i] = array(values.copyOfRange(offset, offset + 9), narrow)
                offset += 9
            } else {
                val value = values[offset++]
                args[i] = if (fn.method.parameterTypes[i] == Long::class.javaPrimitiveType) value.toLong() else if (narrow) value.toFloat() else value
            }
        }
        if ("data" in fn.inputs) args[fn.inputs.indexOf("data")] = array(values.copyOfRange(offset, values.size), narrow)
        else check(offset == values.size, "unused stream arguments ${fn.name}")
        return args
    }

    private fun flatten(value: Any): List<Double> = when (value) {
        is Number -> listOf(value.toDouble())
        is DoubleArray -> value.toList()
        is FloatArray -> value.map { it.toDouble() }
        else -> {
            check(value.javaClass.isRecord, "result is not a value record")
            value.javaClass.recordComponents.map { (it.accessor.invoke(value) as Number).toDouble() }
        }
    }

    // Given the replay data of the Java tests, when replayed, then every result agrees to the last bit.
    private fun replay(functions: Map<String, Fn>, stream: Path) {
        val catalog = Files.readString(Path.of("wasm/src/lib.rs")).split("pub const FUNCTION_NAMES:", limit = 2)[1].split("];", limit = 2)[0]
        val names = Regex("c\"(\\w+)\"").findAll(catalog).map { it.groupValues[1] }.toList()
        val seen = mutableSetOf<String>()
        var count = 0
        var end = -1
        for (line in Files.readAllLines(stream)) {
            check(end == -1, "row after END")
            if (line.startsWith("END ")) { end = line.substring(4).toInt(); continue }
            val fields = line.split("\t")
            check(fields.size == 8 && fields[0] == "R", "invalid stream row")
            val narrow = fields[1] == "f32"
            check(narrow || fields[1] == "f64", "bad width")
            val name = names[fields[2].toInt()] + if (narrow) "_f32" else ""
            val fn = functions[name] ?: throw AssertionError("missing method $name")
            seen.add(name)
            val status = fields[6].toInt()
            try {
                val value = fn.method.invoke(null, *arguments(fn, decode(fields[4]), narrow))
                check(status == 0, "expected an error $line")
                val actual = flatten(value)
                val expected = decode(fields[5])
                check(actual.size == expected.size, "result length $line")
                for (i in expected.indices) {
                    check(actual[i].toRawBits() == expected[i].toRawBits(), "result bits $name ${fields[3]} component $i")
                }
            } catch (invocation: InvocationTargetException) {
                val error = invocation.cause as? ExtremeException ?: throw AssertionError("unexpected failure ${invocation.cause}")
                check(error.detail().code() == status, "status $line got $error")
                val field = error.detail().field().ifEmpty { "-" }
                check(field == fields[7], "field $line")
                check(error.detail().reason().isNotBlank(), "missing reason")
            }
            count++
        }
        check(end == count && count > 10000, "missing or incorrect END")
        for ((name, fn) in functions) {
            if (name !in seen && fn.inputs.isNotEmpty()) println("NO-REPLAY-DATA: $name: the replay stream has no row for it")
        }
        measuredExact()
        println("Kotlin replay: $count rows, equal bits")
    }

    // Given inputs with no uncertainty, when the Measured form runs, then it agrees with the plain call.
    private fun measuredExact() {
        val plain = Extreme.gevReturnLevel(period = 100.0, loc = 10.0, scale = 2.0, shape = 0.1)
        val result = Extreme.gevReturnLevel(Measured.exact(100.0), Measured.exact(10.0), Measured.exact(2.0), Measured.exact(0.1))
        check(result.value().toRawBits() == plain.toRawBits() && result.stdDev() == 0.0, "Measured exact result")
        val noisy = Extreme.gevReturnLevel(Measured.exact(100.0), Measured(10.0, 0.5), Measured(2.0, 0.1), Measured(0.1, 0.02))
        check(noisy.stdDev() > 0.0 && noisy.isAvailable(), "Measured standard deviation")
    }

    private inline fun <reified T : Throwable> fails(message: String, block: () -> Unit): T {
        try {
            block()
        } catch (error: Throwable) {
            if (error is T) return error
            throw AssertionError("$message: wrong error $error")
        }
        throw AssertionError("$message: no error")
    }

    // Given invalid input, when called, then details survive and later calls succeed.
    private fun errors() {
        val saved = fails<ExtremeException>("NaN accepted") { Extreme.gevPdf(Double.NaN, 0.0, 1.0, 0.0) }
        check(saved.kind() == ExtremeException.Kind.INVALID_INPUT && saved.position() == 0, "kind and C position")
        check(saved.detail().field() == "x" && saved.detail().reason().isNotBlank(), "copied strings")
        check("INVALID_INPUT" in saved.message!! && "foundValue" in saved.message!!, "error message fields")
        val sample = fails<ExtremeException>("bad sample") { Extreme.gevLogLikelihood(doubleArrayOf(1.0, Double.NaN), 0.0, 1.0, 0.0) }
        check(sample.detail().field() == "data", "sample field")
        val cov = fails<IllegalArgumentException>("short covariance") {
            Extreme.gevReturnLevelVariance(100.0, 0.0, 1.0, 0.0, DoubleArray(8))
        }
        check("nine" in cov.message!!, "cov length")
        val negative = fails<ExtremeException>("negative scale") { Extreme.gevMean(loc = 0.0, scale = -1.0, shape = 0.0) }
        check(negative.detail().field() == "scale", "named argument error field")
        check(Extreme.gevCdf(x = 0.0) > 0, "default arguments")
        val params = Extreme.gevFitPwm(doubleArrayOf(1.0, 2.0, 3.5, 4.0, 7.0, 8.5, 9.0))
        check(params.scale > 0.0 && params.loc.isFinite() && params.shape.isFinite(), "result field names")
        check(Extreme.version().isNotBlank() && Extreme.errorKind(257) == ExtremeException.Kind.INVALID_INPUT, "version and kind")
        println("Kotlin errors: copied details, default arguments and recovery passed")
    }

    // Given the user page, when checked, then every function, the example and the error example are on it.
    private fun page(functions: Map<String, Fn>) {
        val page = Files.readString(Path.of("kotlin/README.md"))
        for (name in methods().map { it.name.removeSuffix("Propagate") }.toSet()) {
            check("### $name\n" in page && "| `$name` |" in page, "undocumented function $name")
        }
        check(functions.isNotEmpty(), "no function")
        val example = Files.readString(Path.of("kotlin/src/test/kotlin/Example.kt"))
        check("```kotlin\n" + example.trimEnd() + "\n```" in page, "example source differs")
        check("catch (error: ExtremeException)" in page, "missing error example")
        check("## Release notes" in page && "<!-- user-page -->" in page, "page frame")
        check("<!-- package: in preparation -->" !in page, "page is still in preparation")
        for (word in listOf("Maven Central", "Packagist", "NuGet", "Swift package index")) {
            check(word !in page, "the page names $word")
        }
        val dir = Path.of("kotlin/src/main/kotlin/com/ricemath/extreme/kotlin")
        Files.list(dir).use { files ->
            for (file in files.toList()) {
                val head = Files.readAllLines(file).take(3).joinToString("\n")
                check("DO NOT EDIT" in head, "no DO NOT EDIT in $file")
            }
        }
        println("Kotlin user page: all functions, runnable example and error example passed")
    }

    @JvmStatic
    fun main(args: Array<String>) {
        val start = System.nanoTime()
        when (args.firstOrNull()) {
            "coverage" -> coverage()
            "replay" -> replay(coverage(), Path.of(args[1]))
            "errors" -> errors()
            "page" -> page(coverage())
            else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
        }
        check(System.nanoTime() - start < 120_000_000_000L, "the test took more than 2 minutes")
        println("Kotlin test ${args[0]} passed")
    }
}
