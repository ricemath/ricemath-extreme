import Foundation
import XCTest

@testable import RiceMathExtreme

final class CoverageTests: XCTestCase {
    private func headerNames() -> [String] {
        var names: [String] = []
        for header in ["ricemath_extreme.h", "ricemath_extreme_uncertain.h"] {
            let text = readText("capi/include/" + header)
            for line in text.split(separator: "\n") {
                guard line.hasPrefix("int32_t rm_extreme_") || line.hasPrefix("const char *rm_extreme_"),
                    let open = line.firstIndex(of: "("),
                    let start = line.range(of: "rm_extreme_")
                else { continue }
                names.append(String(line[start.lowerBound..<open]))
            }
        }
        return names
    }

    // Given the C headers, when each function name is looked up, then the wrapper calls it or the list names it.
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = headerNames()
        XCTAssertFalse(names.isEmpty, "no function name found in the headers")
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathExtreme")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper source")
        var wrapper = ""
        for file in files { wrapper += readText("swift/Sources/RiceMathExtreme/" + file) }
        var reasons: [String: String] = [:]
        for line in readText("swift/not-in-this-package.tsv").split(separator: "\n") where !line.hasPrefix("#") {
            let fields = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(fields.count, 2, "bad line in not-in-this-package.tsv: \(line)")
            if fields.count == 2 { reasons[fields[0]] = fields[1] }
        }
        for name in names where !wrapper.contains(name + "(") {
            XCTAssertNotNil(reasons[name], "\(name) has no Swift call and no line in swift/not-in-this-package.tsv")
        }
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the headers")
        }
    }
}

final class ReplayTests: XCTestCase {
    private func decode(_ text: Substring) -> [Double] {
        if text.isEmpty { return [] }
        return text.split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16) ?? 0) }
    }

    // Given the stream of results that the Java test replays, when Swift replays it, then every result has the same bits.
    func testReplayOfTheSharedResults() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_EXTREME_RESULTS"] else {
            XCTFail("RICEMATH_EXTREME_RESULTS is not set")
            return
        }
        let stream = try String(contentsOfFile: path, encoding: .utf8)
        let catalog = readText("wasm/src/lib.rs").components(separatedBy: "pub const FUNCTION_NAMES:")[1]
            .components(separatedBy: "];")[0]
        var names: [String] = []
        var rest = Substring(catalog)
        while let start = rest.range(of: "c\"") {
            rest = rest[start.upperBound...]
            guard let end = rest.firstIndex(of: "\"") else { break }
            names.append(String(rest[..<end]))
            rest = rest[end...].dropFirst()
        }
        XCTAssertFalse(names.isEmpty, "no function name in the catalog")
        var seen = Set<String>()
        var rows = 0
        var end = -1
        for line in stream.split(separator: "\n", omittingEmptySubsequences: true) {
            XCTAssertEqual(end, -1, "row after END")
            if line.hasPrefix("END ") { end = Int(line.dropFirst(4)) ?? -2; continue }
            let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
            XCTAssertEqual(fields.count, 8, "invalid row")
            guard fields.count == 8, let index = Int(fields[2]), index < names.count else { continue }
            let narrow = fields[1] == "f32"
            let name = names[index] + (narrow ? "_f32" : "")
            seen.insert(name)
            let status = Int32(fields[6]) ?? -1
            do {
                let actual = try replayCall(name, decode(fields[4]))
                XCTAssertNotNil(actual, "no Swift call for \(name)")
                XCTAssertEqual(status, 0, "expected an error: \(line)")
                let expected = decode(fields[5])
                XCTAssertEqual(actual?.count, expected.count, "result length \(name)")
                for (i, value) in expected.enumerated() where i < (actual?.count ?? 0) {
                    XCTAssertEqual(actual![i].bitPattern, value.bitPattern, "bits \(name) \(fields[3]) component \(i)")
                }
            } catch let error as ExtremeError {
                XCTAssertEqual(error.code, status, "status \(line)")
                XCTAssertEqual(error.field.isEmpty ? "-" : error.field, String(fields[7]), "field \(line)")
                XCTAssertFalse(error.reason.isEmpty, "missing reason")
            }
            rows += 1
        }
        XCTAssertEqual(end, rows, "missing or incorrect END")
        XCTAssertGreaterThan(rows, 10000)
        for name in names {
            XCTAssertTrue(seen.contains(name) && seen.contains(name + "_f32"), "replay misses a width of \(name)")
            XCTAssertTrue(dispatchNames.contains(name), "no Swift replay call for \(name)")
        }
        for name in dispatchNames where !seen.contains(name) {
            print("no replay data for \(name): the shared stream has no row for this function")
        }
    }
}

final class ErrorTests: XCTestCase {
    // Given invalid input, when called, then the error has kind, position, field and reason.
    func testErrorFields() {
        XCTAssertThrowsError(try gevPdf(x: Double.nan, loc: 0, scale: 1, shape: 0)) { error in
            guard let e = error as? ExtremeError else { return XCTFail("wrong error \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.position, 0)
            XCTAssertEqual(e.field, "x")
            XCTAssertFalse(e.reason.isEmpty)
            XCTAssertTrue(e.description.contains("invalidInput"))
        }
        XCTAssertThrowsError(try gevLogLikelihood([1, Double.nan] as [Double], loc: 0, scale: 1, shape: 0)) { error in
            XCTAssertEqual((error as? ExtremeError)?.field, "data")
        }
        XCTAssertGreaterThan(try gevCdf(x: 0.0, loc: 0, scale: 1, shape: 0), 0, "later calls work")
    }

    // Given a wrong argument shape, when called, then the package throws before the C call.
    func testArgumentErrors() {
        XCTAssertThrowsError(try gevReturnLevelVariance(period: 100, loc: 0, scale: 1, shape: 0, cov: [Double](repeating: 0, count: 8))) {
            XCTAssertEqual($0 as? ArgumentError, .covarianceLength(8))
        }
        XCTAssertThrowsError(try hillEstimator([1, 2, 3] as [Double], k: -1)) {
            XCTAssertEqual($0 as? ArgumentError, .negativeCount("k"))
        }
        XCTAssertThrowsError(try gevScore([Double](), loc: 0, scale: 1, shape: 0), "empty sample is rejected by the library")
    }

    // Given the same input in both widths, when called, then the results agree to float precision.
    func testWidths() throws {
        let d = try gevReturnLevel(period: 100, loc: 10, scale: 2, shape: 0.1)
        let f = try gevReturnLevel(period: Float(100), loc: 10, scale: 2, shape: 0.1)
        XCTAssertEqual(Double(f), d, accuracy: 1e-4)
        let fit = try gevFitPwm([1, 2, 3, 4, 5, 7, 9, 12, 20, 30] as [Double])
        XCTAssertGreaterThan(fit.scale, 0)
        XCTAssertFalse(version().isEmpty)
    }
}

final class MeasuredTests: XCTestCase {
    // Given inputs with zero deviation, when called with measured inputs, then the value equals the plain call and the deviation is zero.
    func testMeasuredEqualsPlain() throws {
        let plain = try gevMean(loc: 10, scale: 2, shape: 0.1)
        let m = try gevMean(
            loc: Measured(10, stdDev: 0), scale: Measured(2, stdDev: 0), shape: Measured(0.1, stdDev: 0))
        XCTAssertEqual(m.value, plain)
        XCTAssertEqual(m.stdDev, 0)
        XCTAssertNil(m.note)
        let g = try gevMean(
            loc: Measured(Float(10), stdDev: 0), scale: Measured(2, stdDev: 0), shape: Measured(0.1, stdDev: 0))
        XCTAssertEqual(Double(g.value), plain, accuracy: 1e-4)
    }

    // Given a location with a deviation, when the mean is read, then its deviation equals that of the location.
    func testStdDevPropagates() throws {
        let m = try gevMean(
            loc: Measured(10, stdDev: 0.5), scale: Measured(2, stdDev: 0), shape: Measured(0.1, stdDev: 0))
        XCTAssertEqual(m.stdDev, 0.5, accuracy: 1e-9)
        let p = try gevMeanPropagate(values: [10, 2, 0.1] as [Double], stdDevs: [0.5, 0, 0] as [Double])
        XCTAssertEqual(p.results[0].stdDev, 0.5, accuracy: 1e-9)
        XCTAssertEqual(p.gradient.count, 3)
        XCTAssertEqual(p.gradient[0], 1, accuracy: 1e-9)
        XCTAssertThrowsError(try gevMeanPropagate(values: [10, 2] as [Double], stdDevs: [0, 0] as [Double]))
    }

    // Given a negative deviation, when called, then the error kind is invalidStdDev.
    func testBadStdDev() {
        XCTAssertThrowsError(
            try gevMean(loc: Measured(10, stdDev: -1), scale: Measured(2, stdDev: 0), shape: Measured(0.1, stdDev: 0))
        ) { XCTAssertEqual(($0 as? ExtremeError)?.kind, .invalidStdDev) }
    }
}

final class ThreadTests: XCTestCase {
    // Given four threads, when their calls overlap, then values and errors stay separate.
    func testFourThreads() {
        let failures = Failures()
        DispatchQueue.concurrentPerform(iterations: 4) { thread in
            let location = Double(thread)
            for _ in 0..<100 {
                if (try? gpdMean(loc: location, scale: 2, shape: 0)) != location + 2 {
                    failures.add("wrong value on thread \(thread)")
                }
                do {
                    _ = try gpdMean(loc: location, scale: -1, shape: 0)
                    failures.add("error missing on thread \(thread)")
                } catch let error as ExtremeError {
                    if error.field != "scale" { failures.add("wrong field on thread \(thread)") }
                } catch {
                    failures.add("wrong error type")
                }
            }
        }
        XCTAssertEqual(failures.all, [])
    }
}
