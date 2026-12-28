import com.ricemath.extreme.kotlin.Extreme
import java.util.Locale

fun main() {
    val level = Extreme.gevReturnLevel(period = 100.0, loc = 10.0, scale = 2.0, shape = 0.1)
    println(String.format(Locale.ROOT, "return level: %.6f", level))
    val chance = Extreme.gevSf(x = level, loc = 10.0, scale = 2.0, shape = 0.1)
    println(String.format(Locale.ROOT, "exceedance probability: %.6f", chance))
}
