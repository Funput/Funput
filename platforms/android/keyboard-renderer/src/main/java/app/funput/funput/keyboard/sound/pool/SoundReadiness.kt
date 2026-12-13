package app.funput.funput.keyboard.sound.pool

/** Which samples can play yet, holding back the latest press whose sample is still decoding. */
internal class SoundReadiness {
    private val ready = mutableSetOf<Int>()
    private var waiting: Pair<Int, Float>? = null

    /** The gain to play sample [id] at now, or null while it decodes and the press waits. */
    fun press(id: Int, gain: Float): Float? {
        if (id in ready) return gain
        waiting = id to gain
        return null
    }

    /** Marks sample [id] playable, returning the gain of a press that waited for it. */
    fun decoded(id: Int): Float? {
        ready += id
        val (waitingId, gain) = waiting ?: return null
        if (waitingId != id) return null
        waiting = null
        return gain
    }

    /** Forgets every sample, as a source switch unloads them. */
    fun reset() {
        ready.clear()
        waiting = null
    }
}
