import CHinny
import Foundation

public enum HinnyError: Error, LocalizedError, Equatable {
    case closed
    case embeddedNull
    case native(String)

    public var errorDescription: String? {
        switch self {
        case .closed: "This Hinny handle is closed."
        case .embeddedNull: "Database paths and namespace names cannot contain a NUL byte."
        case .native(let message): message
        }
    }
}

/// The C ABI reports failures through both a sentinel and an owned error string.
private func nativeCall<T>(
    _ body: (UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>) -> T?
) throws -> T {
    var error: UnsafeMutablePointer<CChar>?
    defer { hinny_free_string(error) }
    guard let value = body(&error) else {
        throw HinnyError.native(error.map { String(cString: $0) } ?? "Hinny call failed.")
    }
    return value
}

private func json(_ value: some Encodable) throws -> String {
    String(decoding: try JSONEncoder().encode(value), as: UTF8.self)
}

public final class Database {
    private var handle: OpaquePointer?

    public init(path: String) throws {
        guard !path.utf8.contains(0) else { throw HinnyError.embeddedNull }
        handle = try nativeCall { hinny_open(path, $0) }
    }

    /// Closes the database. Open namespaces have independent lifetimes.
    public func close() {
        if let handle {
            hinny_close(handle)
            self.handle = nil
        }
    }

    deinit { close() }

    /// Supply text fields to create or check a namespace. Omit them to open its stored schema.
    public func namespace(_ name: String, textFields: [String]? = nil) throws -> Namespace {
        guard let handle else { throw HinnyError.closed }
        guard !name.utf8.contains(0) else { throw HinnyError.embeddedNull }
        struct Field: Encodable { let name: String }
        struct Schema: Encodable { let text: [Field] }

        let schema = try textFields.map { try json(Schema(text: $0.map(Field.init))) }
        return try withExtendedLifetime(self) {
            Namespace(handle: try nativeCall { hinny_namespace_open(handle, name, schema, $0) })
        }
    }
}

public struct SearchHit: Decodable {
    public let key: UInt64
    public let score: Double
    /// Stored text fields, when available.
    public let text: [String: String]?
}

public final class Namespace {
    private var handle: OpaquePointer?

    fileprivate init(handle: OpaquePointer) { self.handle = handle }

    public func close() {
        if let handle {
            hinny_namespace_close(handle)
            self.handle = nil
        }
    }

    deinit { close() }

    public func upsert(key: UInt64, text: [String: String]) throws {
        guard let handle else { throw HinnyError.closed }
        struct Document: Encodable {
            let key: UInt64
            let text: [String: String]
        }
        let document = try json(Document(key: key, text: text))
        try withExtendedLifetime(self) {
            try nativeCall { hinny_upsert(handle, document, nil, 0, $0) == 0 ? () : nil }
        }
    }

    public func query(_ text: String, limit: UInt = 10) throws -> [SearchHit] {
        guard let handle else { throw HinnyError.closed }
        struct Query: Encodable {
            let text: String
            let limit: UInt
            let with_text = true
        }
        let query = try json(Query(text: text, limit: limit))
        let hits = try withExtendedLifetime(self) {
            try nativeCall { hinny_query(handle, query, nil, 0, $0) }
        }
        defer { hinny_free_string(hits) }
        return try JSONDecoder().decode([SearchHit].self, from: Data(bytes: hits, count: strlen(hits)))
    }
}
