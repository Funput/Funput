package app.funput.funput.ime.editing.keyevent

import org.junit.Assert.assertEquals
import org.junit.Test

class KeyEventTextPlanTest {
    @Test
    fun emptyPreviousInsertsTheWholeReplacement() {
        assertEquals(KeyEventTextPlan(0, "a"), KeyEventTextPlan.replace("", "a"))
        assertEquals(
            listOf(KeyEventStroke.Text("a")),
            KeyEventTextPlan.replace("", "a").strokes(),
        )
    }

    @Test
    fun prefixGrowthInsertsOnlyTheSuffix() {
        assertEquals(KeyEventTextPlan(0, "h"), KeyEventTextPlan.replace("p", "ph"))
        assertEquals(KeyEventTextPlan(0, "u"), KeyEventTextPlan.replace("ph", "phu"))
    }

    @Test
    fun shrinkDeletesTheDroppedTail() {
        assertEquals(KeyEventTextPlan(1, ""), KeyEventTextPlan.replace("phu", "ph"))
        assertEquals(listOf(KeyEventStroke.Delete), KeyEventTextPlan.replace("phu", "ph").strokes())
    }

    @Test
    fun toneTransformDeletesThenInserts() {
        assertEquals(KeyEventTextPlan(1, "á"), KeyEventTextPlan.replace("a", "á"))
        assertEquals(
            listOf(KeyEventStroke.Delete, KeyEventStroke.Text("á")),
            KeyEventTextPlan.replace("a", "á").strokes(),
        )
    }

    @Test
    fun toneTransformKeepsTheSharedPrefix() {
        assertEquals(KeyEventTextPlan(1, "ô"), KeyEventTextPlan.replace("kho", "khô"))
        assertEquals(KeyEventTextPlan(2, "ời"), KeyEventTextPlan.replace("ngươi", "người"))
        assertEquals(
            listOf(KeyEventStroke.Delete, KeyEventStroke.Text("ô")),
            KeyEventTextPlan.replace("kho", "khô").strokes(),
        )
    }

    @Test
    fun unrelatedReplacementStillDeletesEverything() {
        assertEquals(KeyEventTextPlan(2, "cd"), KeyEventTextPlan.replace("ab", "cd"))
    }

    @Test
    fun sharedPrefixNeverSplitsASurrogatePair() {
        // U+1F600 and U+1F601 share their high surrogate; both must be rewritten whole.
        assertEquals(KeyEventTextPlan(2, "😁"), KeyEventTextPlan.replace("😀", "😁"))
    }

    @Test
    fun identicalBuffersEmitNothing() {
        assertEquals(emptyList<KeyEventStroke>(), KeyEventTextPlan.replace("á", "á").strokes())
    }
}
