import Foundation
import RiceMathExtreme

do {
    let level = try gevReturnLevel(period: 100.0, loc: 10.0, scale: 2.0, shape: 0.1)
    print(String(format: "return level: %.6f", level))
    let probability = try gevSf(x: level, loc: 10.0, scale: 2.0, shape: 0.1)
    print(String(format: "exceedance probability: %.6f", probability))
} catch {
    print("error: \(error)")
}
