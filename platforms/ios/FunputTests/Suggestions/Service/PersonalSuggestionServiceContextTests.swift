import Foundation
import KeyboardInput
import KeyboardLayout
import KeyboardRenderer
import PersonalSuggestions
import Testing

/// What the service does with the word a prefix is being typed after: forwarding
/// it, asking for a prediction when there is no prefix, and what a prediction
/// looks like once it comes back.
@MainActor
struct PersonalSuggestionServiceContextTests {
    @Test("The context reaches both the learn and the query")
    func forwardsContext() throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        _ = factory.configure(service)

        // "xin" finishes on a space, so it is what the next word follows.
        service.update(.init(prefix: "", completedToken: "xin", context: "xin"), canQuery: true)
        service.update(.init(prefix: "ch", completedToken: nil, context: "xin"), canQuery: true)

        let worker = try #require(factory.workers.first)
        #expect(worker.events.compactMap(\.learned).last?.context == nil)
        #expect(worker.events.compactMap(\.query).last?.context == "xin")

        // The word that follows is learned against the context, not after it.
        service.update(.init(prefix: "", completedToken: "chào", context: "chào"), canQuery: true)
        let learned = try #require(worker.events.compactMap(\.learned).last)
        #expect(learned.token == "chào")
        #expect(learned.context == "xin")
    }

    @Test("Two words reach the query, and the learn still takes the word before")
    func forwardsTwoWords() throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        _ = factory.configure(service)

        service.update(.init(prefix: "", completedToken: "ơn", context: "ơn", older: "cảm"), canQuery: true)
        let worker = try #require(factory.workers.first)
        #expect(worker.events.compactMap(\.query).last?.context == "cảm ơn")

        service.update(.init(prefix: "", completedToken: "bạn", context: "bạn", older: "ơn"), canQuery: true)
        let learned = try #require(worker.events.compactMap(\.learned).last)
        #expect(learned.token == "bạn")
        #expect(learned.context == "ơn", "the engine reads the word before that off its journal")
    }

    @Test("A context with no prefix asks for a prediction")
    func predictsAfterASpace() throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        _ = factory.configure(service)

        service.update(.init(prefix: "", completedToken: "xin", context: "xin"), canQuery: true)

        let worker = try #require(factory.workers.first)
        let query = try #require(worker.events.compactMap(\.query).last)
        #expect(query.prefix.isEmpty)
        #expect(query.context == "xin")
    }

    @Test("The first letter is asked about, with the word before it")
    func firstLetterAsksWithContext() throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        _ = factory.configure(service)

        service.update(.init(prefix: "", completedToken: "xin", context: "xin"), canQuery: true)
        let worker = try #require(factory.workers.first)
        let afterSpace = worker.events.compactMap(\.query).count

        service.update(.init(prefix: "c", completedToken: nil, context: "xin"), canQuery: true)
        let queries = worker.events.compactMap(\.query)
        #expect(queries.count == afterSpace + 1)
        #expect(queries.last?.prefix == "c")
        #expect(queries.last?.context == "xin")
    }

    @Test("A prediction can be accepted, replacing nothing")
    func acceptsAPrediction() async throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        var delivered: [[KeyboardSuggestionCandidate]] = []
        service.onCandidates = { _, values in if !values.isEmpty { delivered.append(values) } }
        _ = factory.configure(service)

        service.update(.init(prefix: "", completedToken: "xin", context: "xin"), canQuery: true)
        let worker = try #require(factory.workers.first)
        worker.emit(["chào"], for: try #require(worker.events.compactMap(\.query).last))
        await Task.yield()

        let candidate = try #require(delivered.last?.first)
        let acceptance = try #require(
            service.acceptance(for: candidate),
            "a prediction nobody can tap is no use at all"
        )
        #expect(acceptance.0.isEmpty)
        #expect(acceptance.1 == "chào")
    }

    @Test("Shift decides the case a prediction has no prefix to take")
    func shiftCapitalizesAPrediction() async throws {
        let factory = SuggestionWorkerFactorySpy()
        let service = factory.makeService()
        var delivered: [[KeyboardSuggestionCandidate]] = []
        service.onCandidates = { _, values in if !values.isEmpty { delivered.append(values) } }
        _ = factory.configure(service)

        service.update(
            .init(prefix: "", completedToken: "xin", context: "xin"),
            canQuery: true,
            shift: .uppercase
        )
        let worker = try #require(factory.workers.first)
        worker.emit(["chào"], for: try #require(worker.events.compactMap(\.query).last))
        await Task.yield()

        #expect(delivered.last?.first?.text == "Chào")
    }
}
