package app.funput.funput.keyboard.sound.pool

import android.content.Context
import android.media.AudioAttributes
import android.media.SoundPool
import app.funput.funput.keyboard.sound.KeyboardSoundKind
import app.funput.funput.keyboard.sound.pool.KeyboardSoundSource.Sample
import java.util.concurrent.Executors

/**
 * The samples of the one sound source in use, decoded ahead of the first press.
 *
 * A [SoundPool] rather than a player per press: it keeps the sounds decoded and mixes up to
 * [MaxStreams] at once, so fast typing overlaps instead of cutting the last press short. Loading
 * reads resources and files and every pool call crosses into the audio service, so the pool lives
 * on one worker thread and callers only enqueue. Decoding finishes after `load` returns, and the
 * pool ignores a sample still decoding, so the press that switched sources waits for its sample.
 */
internal class KeyboardSoundPool {
    private val worker = Executors.newSingleThreadExecutor { task ->
        Thread(task, "funput-key-sounds").apply { isDaemon = true }
    }

    // Confined to the worker.
    private var pool: SoundPool? = null
    private var loadedSource: KeyboardSoundSource? = null
    private var soundIds: Map<KeyboardSoundKind, Int> = emptyMap()
    private val readiness = SoundReadiness()

    fun load(context: Context, source: KeyboardSoundSource) {
        val appContext = context.applicationContext
        worker.execute { loadOnWorker(appContext, source) }
    }

    fun play(context: Context, source: KeyboardSoundSource, kind: KeyboardSoundKind, gain: Float) {
        val appContext = context.applicationContext
        worker.execute {
            loadOnWorker(appContext, source)
            val id = soundIds[kind] ?: return@execute
            readiness.press(id, gain)?.let { start(id, it) }
        }
    }

    private fun loadOnWorker(appContext: Context, source: KeyboardSoundSource) {
        if (source == loadedSource) return
        val pool = pool ?: makePool().also { pool = it }
        soundIds.values.distinct().forEach(pool::unload)
        readiness.reset()
        // Kinds sharing a sample, as a recorded sound's do, decode it once.
        val samples = source.samples
        val loaded = samples.values.distinct().associateWith { sample -> pool.load(appContext, sample) }
        soundIds = samples.mapValues { (_, sample) -> loaded.getValue(sample) }
        loadedSource = source
    }

    private fun SoundPool.load(appContext: Context, sample: Sample): Int = when (sample) {
        is Sample.Resource -> load(appContext, sample.id, Priority)
        is Sample.Path -> load(sample.path, Priority)
    }

    private fun onDecoded(id: Int, succeeded: Boolean) {
        if (!succeeded || id !in soundIds.values) return
        readiness.decoded(id)?.let { start(id, it) }
    }

    private fun start(id: Int, gain: Float) {
        pool?.play(id, gain, gain, Priority, NoLoop, NormalRate)
    }

    // The pool reports decoding on the main looper, since the worker has none.
    private fun makePool(): SoundPool = SoundPool.Builder()
        .setMaxStreams(MaxStreams)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_ASSISTANCE_SONIFICATION)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build(),
        )
        .build()
        .apply {
            setOnLoadCompleteListener { _, id, status -> worker.execute { onDecoded(id, status == LoadSucceeded) } }
        }

    companion object {
        private const val MaxStreams = 4
        private const val Priority = 1
        private const val NoLoop = 0
        private const val NormalRate = 1f
        private const val LoadSucceeded = 0
    }
}
