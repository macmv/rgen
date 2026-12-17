// # only v12 #

package net.macmv.rgen.rust;

import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.Locale;
import java.util.Properties;

/**
 * Loads the rust library. There are two kinds of jar, and exactly one of them applies:
 * <p>
 * Release jars (`-Prelease`) bundle the generator library (`rgen-jni-impl`) for each platform under
 * `/natives/<os>-<arch>/`. It is extracted to a temp file and loaded directly. These can't be hot
 * reloaded.
 * <p>
 * Dev jars bundle no library. Instead they contain `/natives/dev.properties`, which holds the
 * absolute path of the hot-reloading shim (`rgen-jni`) in the build directory of the machine that
 * built the jar. That is loaded directly, which is what makes `/reload` work.
 * <p>
 * A jar with neither is broken, and fails with an error saying so.
 */
public class NativeLoader {
  private static boolean dev = false;

  /**
   * Returns true if the bundled (release) library was loaded, which can't be hot reloaded.
   */
  public static boolean isDev() {
    return dev;
  }

  static void load() {
    String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
    String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);

    String osId = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
    String archId = (arch.equals("aarch64") || arch.equals("arm64")) ? "aarch64" : "x86_64";
    String file = osId.equals("windows") ? "rgen_jni_impl.dll"
      : osId.equals("macos") ? "librgen_jni_impl.dylib" : "librgen_jni_impl.so";

    String resource = "/natives/" + osId + "-" + archId + "/" + file;

    try (InputStream in = NativeLoader.class.getResourceAsStream(resource)) {
      dev = in == null;
      if (dev) {
        // Dev build: nothing is bundled, so load the shim from the path recorded at build time.
        try (InputStream dev = NativeLoader.class.getResourceAsStream("/natives/dev.properties")) {
          if (dev == null) {
            throw new RuntimeException(
              "This rgen jar is broken: it has neither a bundled native library (" + resource
                + ") nor /natives/dev.properties.");
          }

          Properties props = new Properties();
          props.load(dev);

          String shim = props.getProperty("shim");
          if (shim == null) {
            throw new RuntimeException("/natives/dev.properties does not have a `shim` entry");
          }
          if (!new File(shim).isFile()) {
            throw new RuntimeException("This is a dev jar, and the library it was built against is gone: "
              + shim + ". Dev jars only work on the machine and checkout that built them. Rebuild the"
              + " jar.");
          }

          System.load(shim);
        } catch (IOException e) {
          throw new RuntimeException("Failed to read /natives/dev.properties", e);
        }
      } else {
        // Release build: extract the bundled library.

        // A fresh directory per launch, so two running games never collide.
        File dir = Files.createTempDirectory("rgen-native").toFile();
        File target = new File(dir, file);
        Files.copy(in, target.toPath(), StandardCopyOption.REPLACE_EXISTING);
        target.deleteOnExit();
        dir.deleteOnExit();

        System.load(target.getAbsolutePath());
      }
    } catch (IOException e) {
      throw new RuntimeException("Failed to extract the rgen native library", e);
    }
  }
}
