package app.funput.funput.keyboard.sound.pool

import androidx.annotation.RawRes
import app.funput.funput.keyboard.sound.KeyboardSoundKind
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import java.io.File

/**
 * Where the samples of a non-system key sound come from. The pool keeps one source loaded and
 * reloads only when the source changes, so a source must compare equal exactly when its samples
 * are the same: a replaced recording gets a new file name, never new bytes under the old one.
 */
internal sealed interface KeyboardSoundSource {
    /** The sample each kind of press plays; kinds may share one. */
    val samples: Map<KeyboardSoundKind, Sample>

    /** One of the styles Funput bundles, with a file of its own for each kind. */
    data class Bundled(val style: KeyboardSoundStyle) : KeyboardSoundSource {
        override val samples: Map<KeyboardSoundKind, Sample>
            get() = KeyboardSoundKind.entries
                .mapNotNull { kind -> style.rawResource(kind)?.let { kind to Sample.Resource(it) } }
                .toMap()
    }

    /** A sound the user picked, played for every kind of press. */
    data class Recorded(val file: File) : KeyboardSoundSource {
        override val samples: Map<KeyboardSoundKind, Sample>
            get() = KeyboardSoundKind.entries.associateWith { Sample.Path(file.path) }
    }

    /** One decodable sound: a raw resource of this module, or a file on disk. */
    sealed interface Sample {
        data class Resource(@param:RawRes val id: Int) : Sample

        data class Path(val path: String) : Sample
    }
}
