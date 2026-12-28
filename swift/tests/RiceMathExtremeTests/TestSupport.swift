import Foundation
import XCTest

@testable import RiceMathExtreme

/// The root of the repository, found from the place of this file.
let repositoryRoot: URL = {
    var url = URL(fileURLWithPath: #filePath)
    for _ in 0..<4 { url.deleteLastPathComponent() }
    return url
}()

func readText(_ relative: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    do {
        return try String(contentsOf: repositoryRoot.appendingPathComponent(relative), encoding: .utf8)
    } catch {
        XCTFail("cannot read \(relative): \(error)", file: file, line: line)
        return ""
    }
}

func flat(_ v: Double) -> [Double] { [v] }
func flat(_ v: Float) -> [Double] { [Double(v)] }
func flat(_ v: Int) -> [Double] { [Double(v)] }
func flat(_ v: [Double]) -> [Double] { v }
func flat(_ v: [Float]) -> [Double] { v.map { Double($0) } }
func flat<T: BinaryFloatingPoint>(_ v: Params<T>) -> [Double] {
    [Double(v.loc), Double(v.scale), Double(v.shape)]
}
func flat<T: BinaryFloatingPoint>(_ v: LMoments<T>) -> [Double] {
    [Double(v.l1), Double(v.l2), Double(v.l3), Double(v.t3)]
}

/// A counter that four threads can add to.
final class Failures: @unchecked Sendable {
    private let lock = NSLock()
    private var messages: [String] = []
    func add(_ message: String) { lock.lock(); messages.append(message); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return messages }
}
