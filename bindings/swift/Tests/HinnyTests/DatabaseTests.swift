import Foundation
import Hinny
import XCTest

final class DatabaseTests: XCTestCase {
    func testCloseReopenAndQuery() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        let db = try Database(path: directory.path)
        XCTAssertThrowsError(try db.namespace("missing")) { error in
            guard case HinnyError.native(let message) = error else { return XCTFail("\(error)") }
            XCTAssertFalse(message.isEmpty)
        }
        XCTAssertThrowsError(try db.namespace("docs\0other", textFields: ["body"])) { error in
            XCTAssertEqual(error as? HinnyError, .embeddedNull)
        }
        let docs = try db.namespace("docs", textFields: ["body"])
        db.close()
        db.close()
        XCTAssertThrowsError(try db.namespace("docs")) { error in
            XCTAssertEqual(error as? HinnyError, .closed)
        }
        let body = "A lease for \"Café\"\nnear the park"
        try docs.upsert(key: .max, text: ["body": body])
        docs.close()
        docs.close()
        XCTAssertThrowsError(try docs.query("lease")) { error in
            XCTAssertEqual(error as? HinnyError, .closed)
        }

        let reopened = try Database(path: directory.path)
        let reader = try reopened.namespace("docs")
        defer {
            reader.close()
            reopened.close()
        }
        let hits = try reader.query("lease")
        XCTAssertEqual(hits.map(\.key), [UInt64.max])
        XCTAssertEqual(hits.first?.text?["body"], body)
        XCTAssertTrue(try reader.query("absent").isEmpty)
    }
}
