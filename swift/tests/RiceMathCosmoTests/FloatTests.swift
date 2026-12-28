import XCTest

@testable import RiceMathCosmo

/// The `Float` overloads give the same number as the `Double` overloads, within `Float` rounding.
final class FloatTests: XCTestCase {
    func testFloatFormsAgreeWithDoubleForms() throws {
        let m64 = Params.flat(h0: 70, om0: 0.3)
        let m32 = ParamsF32.flat(h0: 70, om0: 0.3)
        let pairs: [(Double, Float)] = [
            (try Cosmo.eFunction(m64, 1.0), try Cosmo.eFunction(m32, 1.0)),
            (try Cosmo.comovingDistance(m64, 1.0), try Cosmo.comovingDistance(m32, 1.0)),
            (try Cosmo.age(m64, 0.5), try Cosmo.age(m32, 0.5)),
            (try Cosmo.hubbleTime(m64), try Cosmo.hubbleTime(m32)),
            (try Cosmo.comovingDistanceBetween(m64, 0.5, 2), try Cosmo.comovingDistanceBetween(m32, 0.5, 2)),
        ]
        for (wide, narrow) in pairs {
            XCTAssertEqual(Double(narrow), wide, accuracy: abs(wide) * 1e-5)
        }
    }

    func testFloatModelValues() throws {
        let m = try Cosmo.model(ParamsF32.flat(h0: 70, om0: 0.3))
        XCTAssertTrue(m.flat)
        XCTAssertEqual(m.ode0, 0.7, accuracy: 1e-6)
    }

    func testFloatErrorHasTheSameKind() {
        XCTAssertThrowsError(try Cosmo.comovingDistance(ParamsF32.flat(h0: 70, om0: 0.3), -1)) {
            XCTAssertEqual(($0 as? CosmoError)?.kind, .invalidInput)
            XCTAssertEqual(($0 as? CosmoError)?.field, "z")
        }
    }
}
