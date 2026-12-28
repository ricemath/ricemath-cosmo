import CRiceMathCosmo
import Foundation

/// The kind of an error of the C library.
public enum CosmoErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case badStdDev = 7
    case badCorrelation = 8
    case unavailable = 9
}

/// An error that a call of the library throws.
public struct CosmoError: Error, Sendable, CustomStringConvertible {
    /// The full C status code: kind + 256 * (position + 1).
    public let code: Int32
    /// The kind of the error; `nil` when this version does not know the kind.
    public let kind: CosmoErrorKind?
    /// The zero-based C argument position, or `nil` when the error has no position.
    public let position: Int?
    /// The name of the input that caused the error, or an empty text.
    public let field: String
    /// A text that says why the call failed, or an empty text.
    public let reason: String
    /// The expected count, when the library gives it.
    public let expected: UInt64?
    /// The found count, when the library gives it.
    public let found: UInt64?
    /// The index, when the library gives it.
    public let index: UInt64?
    /// The expected value, when the library gives it.
    public let expectedValue: Double?
    /// The found value, when the library gives it.
    public let foundValue: Double?

    init(status: Int32, detail: rm_cosmo_error_detail) {
        code = status
        kind = CosmoErrorKind(rawValue: status & 0xFF)
        position = status >> 8 > 0 ? Int(status >> 8) - 1 : nil
        field = cText(detail.field)
        reason = cText(detail.reason)
        expected = detail.set & UInt32(RM_COSMO_DETAIL_EXPECTED) != 0 ? detail.expected : nil
        found = detail.set & UInt32(RM_COSMO_DETAIL_FOUND) != 0 ? detail.found : nil
        index = detail.set & UInt32(RM_COSMO_DETAIL_INDEX) != 0 ? detail.index : nil
        expectedValue = detail.set & UInt32(RM_COSMO_DETAIL_EXPECTED_VALUE) != 0
            ? detail.expected_value : nil
        foundValue = detail.set & UInt32(RM_COSMO_DETAIL_FOUND_VALUE) != 0
            ? detail.found_value : nil
    }

    public var description: String {
        "CosmoError(\(kind.map { "\($0)" } ?? "unknown"), field: \(field), reason: \(reason))"
    }
}

func cText<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func checkStatus(_ status: Int32, _ detail: rm_cosmo_error_detail) throws {
    if status != 0 { throw CosmoError(status: status, detail: detail) }
}

func checkPropagateInputs(
    _ n: Int, _ values: Int, _ stdDevs: Int, _ correlation: Int?
) throws {
    var detail = rm_cosmo_error_detail()
    let bad: String
    if values != n {
        bad = "values"
    } else if stdDevs != n {
        bad = "std_dev"
    } else if let correlation, correlation != n * n {
        bad = "corr"
    } else {
        return
    }
    withUnsafeMutableBytes(of: &detail.field) { raw in
        for (i, byte) in bad.utf8.enumerated() where i < raw.count - 1 { raw[i] = byte }
    }
    detail.expected = UInt64(n)
    detail.set = UInt32(RM_COSMO_DETAIL_EXPECTED)
    throw CosmoError(status: RM_COSMO_INVALID_INPUT, detail: detail)
}

/// A cosmology model with `Double` numbers.
public struct Params: Sendable, Equatable {
    public var h0, om0, ode0, tCmb0, nEff, w0, wa: Double
    /// 0 flat, 1 curved.
    public var kind: Int32
    /// 0 Lambda, 1 constant w, 2 w0 and wa.
    public var darkEnergy: Int32

    public init(
        h0: Double, om0: Double, ode0: Double = 0, tCmb0: Double = 0, nEff: Double = 0,
        w0: Double = -1, wa: Double = 0, kind: Int32 = 0, darkEnergy: Int32 = 0
    ) {
        self.h0 = h0; self.om0 = om0; self.ode0 = ode0; self.tCmb0 = tCmb0
        self.nEff = nEff; self.w0 = w0; self.wa = wa; self.kind = kind
        self.darkEnergy = darkEnergy
    }

    /// A flat Lambda model with no radiation.
    public static func flat(h0: Double, om0: Double) -> Params { Params(h0: h0, om0: om0) }

    var c: rm_cosmo_params {
        rm_cosmo_params(h0: h0, om0: om0, ode0: ode0, t_cmb0: tCmb0, n_eff: nEff, w0: w0, wa: wa,
                        kind: kind, dark_energy: darkEnergy)
    }

    init(_ c: rm_cosmo_params) {
        self.init(h0: c.h0, om0: c.om0, ode0: c.ode0, tCmb0: c.t_cmb0, nEff: c.n_eff, w0: c.w0,
                  wa: c.wa, kind: c.kind, darkEnergy: c.dark_energy)
    }
}

/// A cosmology model with `Float` numbers.
public struct ParamsF32: Sendable, Equatable {
    public var h0, om0, ode0, tCmb0, nEff, w0, wa: Float
    public var kind: Int32
    public var darkEnergy: Int32

    public init(
        h0: Float, om0: Float, ode0: Float = 0, tCmb0: Float = 0, nEff: Float = 0,
        w0: Float = -1, wa: Float = 0, kind: Int32 = 0, darkEnergy: Int32 = 0
    ) {
        self.h0 = h0; self.om0 = om0; self.ode0 = ode0; self.tCmb0 = tCmb0
        self.nEff = nEff; self.w0 = w0; self.wa = wa; self.kind = kind
        self.darkEnergy = darkEnergy
    }

    public static func flat(h0: Float, om0: Float) -> ParamsF32 { ParamsF32(h0: h0, om0: om0) }

    var c: rm_cosmo_params_f32 {
        rm_cosmo_params_f32(h0: h0, om0: om0, ode0: ode0, t_cmb0: tCmb0, n_eff: nEff, w0: w0,
                            wa: wa, kind: kind, dark_energy: darkEnergy)
    }

    init(_ c: rm_cosmo_params_f32) {
        self.init(h0: c.h0, om0: c.om0, ode0: c.ode0, tCmb0: c.t_cmb0, nEff: c.n_eff, w0: c.w0,
                  wa: c.wa, kind: c.kind, darkEnergy: c.dark_energy)
    }
}

/// A number with a standard deviation (`Double`).
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number with a standard deviation (`Float`).
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A cosmology model whose real fields are measured numbers (`Double`).
public struct ParamsU: Sendable, Equatable {
    public var h0, om0, ode0, tCmb0, nEff, w0, wa: Measured
    public var kind: Int32
    public var darkEnergy: Int32

    public init(
        h0: Measured, om0: Measured, ode0: Measured = Measured(0), tCmb0: Measured = Measured(0),
        nEff: Measured = Measured(0), w0: Measured = Measured(-1), wa: Measured = Measured(0),
        kind: Int32 = 0, darkEnergy: Int32 = 0
    ) {
        self.h0 = h0; self.om0 = om0; self.ode0 = ode0; self.tCmb0 = tCmb0
        self.nEff = nEff; self.w0 = w0; self.wa = wa; self.kind = kind
        self.darkEnergy = darkEnergy
    }

    var c: rm_cosmo_params_u {
        rm_cosmo_params_u(h0: h0.c, om0: om0.c, ode0: ode0.c, t_cmb0: tCmb0.c, n_eff: nEff.c,
                          w0: w0.c, wa: wa.c, kind: kind, dark_energy: darkEnergy)
    }
}

/// A cosmology model whose real fields are measured numbers (`Float`).
public struct ParamsF32U: Sendable, Equatable {
    public var h0, om0, ode0, tCmb0, nEff, w0, wa: MeasuredF32
    public var kind: Int32
    public var darkEnergy: Int32

    public init(
        h0: MeasuredF32, om0: MeasuredF32, ode0: MeasuredF32 = MeasuredF32(0),
        tCmb0: MeasuredF32 = MeasuredF32(0), nEff: MeasuredF32 = MeasuredF32(0),
        w0: MeasuredF32 = MeasuredF32(-1), wa: MeasuredF32 = MeasuredF32(0),
        kind: Int32 = 0, darkEnergy: Int32 = 0
    ) {
        self.h0 = h0; self.om0 = om0; self.ode0 = ode0; self.tCmb0 = tCmb0
        self.nEff = nEff; self.w0 = w0; self.wa = wa; self.kind = kind
        self.darkEnergy = darkEnergy
    }

    var c: rm_cosmo_params_f32_u {
        rm_cosmo_params_f32_u(h0: h0.c, om0: om0.c, ode0: ode0.c, t_cmb0: tCmb0.c,
                              n_eff: nEff.c, w0: w0.c, wa: wa.c, kind: kind,
                              dark_energy: darkEnergy)
    }
}

/// The note that comes with a result that has a standard deviation.
public struct CosmoNote: Sendable, Equatable {
    /// The raw note code; 0 means there is nothing to report.
    public let code: Int32
    init(_ code: Int32) { self.code = code }
    /// True when the result has no note.
    public var isNone: Bool { code == 0 }
    /// True when an input is near a limit of the method.
    public var isNearLimit: Bool { code & 0xFF == RM_COSMO_NOTE_NEAR_LIMIT }
    /// True when the value or its standard deviation is not available (NaN).
    public var isUnavailable: Bool { code & 0xFF == RM_COSMO_NOTE_UNAVAILABLE }
    /// The zero-based position of the input that the note is about, if any.
    public var input: Int? { code >> 8 > 0 ? Int(code >> 8) - 1 : nil }
    /// A static text for the note.
    public var text: String { String(cString: rm_cosmo_note_text(code & 0xFF)) }
}

/// A result with a standard deviation and a note (`Double`).
public struct Uncertain: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: CosmoNote
    init(_ c: rm_measured_out) {
        value = c.value; stdDev = c.std_dev; note = CosmoNote(c.note)
    }
}

/// A result with a standard deviation and a note (`Float`).
public struct UncertainF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: CosmoNote
    init(_ c: rm_measured_out_f32) {
        value = c.value; stdDev = c.std_dev; note = CosmoNote(c.note)
    }
}

/// The result of a propagation with arrays: value, deviation, note and partial derivatives.
public struct Propagated: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let note: CosmoNote
    public let gradient: [Double]
}

/// The result of a propagation with arrays (`Float`).
public struct PropagatedF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: CosmoNote
    public let gradient: [Float]
}

/// The values of a model (`Double`).
public struct ModelValues: Sendable, Equatable {
    public let h0, om0, ode0, ogamma0, onu0, or0, ok0: Double
    public let flat: Bool
    init(_ c: rm_cosmo_model_values) {
        h0 = c.h0; om0 = c.om0; ode0 = c.ode0; ogamma0 = c.ogamma0; onu0 = c.onu0
        or0 = c.or0; ok0 = c.ok0; flat = c.flat != 0
    }
}

/// The values of a model (`Float`).
public struct ModelValuesF32: Sendable, Equatable {
    public let h0, om0, ode0, ogamma0, onu0, or0, ok0: Float
    public let flat: Bool
    init(_ c: rm_cosmo_model_values_f32) {
        h0 = c.h0; om0 = c.om0; ode0 = c.ode0; ogamma0 = c.ogamma0; onu0 = c.onu0
        or0 = c.or0; ok0 = c.ok0; flat = c.flat != 0
    }
}

/// A number of a named parameter set, with its errors. Missing values are NaN.
public struct SetNumber: Sendable, Equatable {
    public let value, errPlus, errMinus: Double
    init(_ c: rm_cosmo_set_number) {
        value = c.value; errPlus = c.err_plus; errMinus = c.err_minus
    }
}

/// The values of a named parameter set.
public struct SetValues: Sendable, Equatable {
    public let h0, om0, ode0, obH2, ocH2, nS, sigma8: SetNumber
    public let tCmb0, nEff, sumMNuEv, ob0: Double
    init(_ c: rm_cosmo_set_values) {
        h0 = SetNumber(c.h0); om0 = SetNumber(c.om0); ode0 = SetNumber(c.ode0)
        obH2 = SetNumber(c.ob_h2); ocH2 = SetNumber(c.oc_h2); nS = SetNumber(c.n_s)
        sigma8 = SetNumber(c.sigma8); tCmb0 = c.t_cmb0; nEff = c.n_eff
        sumMNuEv = c.sum_m_nu_ev; ob0 = c.ob0
    }
}

/// The description of one key of the settings.
public struct KeyInfo: Sendable, Equatable {
    public let hasDefault: Bool
    public let defaultValue, min, max: Double
    public let minOpen: Bool
    public let key, unit, defaultName, citation, locator, text: String
    init(_ c: rm_cosmo_key_info) {
        hasDefault = c.has_default != 0; defaultValue = c.default_value; min = c.min
        max = c.max; minOpen = c.min_open != 0; key = cText(c.key); unit = cText(c.unit)
        defaultName = cText(c.default_name); citation = cText(c.citation)
        locator = cText(c.locator); text = cText(c.text)
    }
}

/// The functions of the library. Each function throws `CosmoError` when the C call fails.
public enum Cosmo {
    /// The version text of the C library.
    public static func version() -> String { String(cString: rm_cosmo_version()) }

    /// The kind number of a C status code.
    public static func errorKind(_ code: Int32) -> Int32 { rm_cosmo_error_kind(code) }

    /// The name of the kind of a C status code.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_cosmo_error_kind_name(code))
    }

    /// The name of a C status.
    public static func statusName(_ status: Int32) -> String {
        String(cString: rm_cosmo_status_name(status))
    }

    /// The text of a note code.
    public static func noteText(_ note: Int32) -> String {
        String(cString: rm_cosmo_note_text(note))
    }

    /// The number of named parameter sets.
    public static func setCount() -> Int { rm_cosmo_set_count() }

    /// The key of the named parameter set at an index.
    public static func setKey(_ index: Int) throws -> String {
        var buffer = [CChar](repeating: 0, count: 256)
        let status = rm_cosmo_set_key(index, &buffer, buffer.count)
        try checkStatus(status, rm_cosmo_error_detail())
        return cArrayText(buffer)
    }

    /// The values of a named parameter set.
    public static func setValuesOf(_ key: String) throws -> SetValues {
        var cOut = rm_cosmo_set_values()
        var cDetail = rm_cosmo_error_detail()
        let status = rm_cosmo_set_values_of(key, &cOut, &cDetail)
        try checkStatus(status, cDetail)
        return SetValues(cOut)
    }
}

/// The settings of the library: named numbers that you set, read, and use for calls.
/// A `Settings` value guards its C block with a lock, so threads may share it.
public final class Settings: @unchecked Sendable {
    private let handle: UnsafeMutableRawPointer
    private let lock = NSLock()

    /// Makes settings with the default values.
    public init() throws {
        handle = UnsafeMutableRawPointer.allocate(
            byteCount: rm_cosmo_settings_size(), alignment: rm_cosmo_settings_align())
        let status = rm_cosmo_settings_default(handle)
        if status != 0 {
            handle.deallocate()
            throw CosmoError(status: status, detail: rm_cosmo_error_detail())
        }
    }

    deinit { handle.deallocate() }

    func withHandle<T>(_ body: (UnsafeMutableRawPointer) throws -> T) rethrows -> T {
        lock.lock()
        defer { lock.unlock() }
        return try body(handle)
    }

    /// The number of keys that `keyInfo` describes.
    public static var keyCount: Int { rm_cosmo_settings_info_count() }

    /// The description of the key at an index.
    public static func keyInfo(_ index: Int) throws -> KeyInfo {
        var cOut = rm_cosmo_key_info()
        var cDetail = rm_cosmo_error_detail()
        let status = rm_cosmo_settings_info(index, &cOut, &cDetail)
        try checkStatus(status, cDetail)
        return KeyInfo(cOut)
    }

    /// The settings as YAML text.
    public func yaml() throws -> String {
        try withHandle { h in
            var capacity = 4096
            while true {
                var buffer = [CChar](repeating: 0, count: capacity)
                var needed = 0
                var cDetail = rm_cosmo_error_detail()
                let status = rm_cosmo_settings_yaml(h, &buffer, capacity, &needed, &cDetail)
                try checkStatus(status, cDetail)
                if needed < capacity { return cArrayText(buffer) }
                capacity = needed + 1
            }
        }
    }
}

func cArrayText(_ buffer: [CChar]) -> String {
    String(decoding: buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
}
