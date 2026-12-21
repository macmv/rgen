package net.macmv.rgen.rust;

import com.google.gson.Gson;

import java.io.File;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Reader;
import java.io.Writer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

// Settings that are only used in dev mode. The native library loads the same file java writes.
public class DevSettings {
  public String climate_type_override = null;
  public String geographic_type_override = null;

  public static final String[] CLIMATE_TYPES = {
    "ice_cap", "tundra", "sub_arctic", "cool_temperate", "dry_temperate", "warm_temperate",
    "wet_temperate", "mediterranean", "monsoon", "savanna", "hot_desert", "bad_lands", "tropical",
    "debug_climate", "geo_test",
  };
  public static final String[] GEOGRAPHIC_TYPES = {
    "mushroom_island", "ocean", "beach", "delta", "canyon", "river", "standard", "hills", "mountains",
  };

  public DevSettings copy() {
    DevSettings s = new DevSettings();
    s.climate_type_override = climate_type_override;
    s.geographic_type_override = geographic_type_override;
    return s;
  }

  // Shared with rust, which reads this file itself (see `DevSettings::load` in rgen-biome).
  private static final String FILE_NAME = "rgen_dev_settings.json";
  private static final Gson GSON = new Gson();

  /**
   * Loads the settings saved in the given world directory, or defaults if there are none.
   */
  public static DevSettings load(File world_dir) {
    File file = new File(world_dir, FILE_NAME);
    if (file.isFile()) {
      try (Reader r = new InputStreamReader(Files.newInputStream(file.toPath()), StandardCharsets.UTF_8)) {
        DevSettings s = GSON.fromJson(r, DevSettings.class);
        if (s != null) return s;
      } catch (IOException | RuntimeException e) {
        System.err.println("Failed to load " + file + ", using defaults: " + e);
      }
    }
    return new DevSettings();
  }

  /**
   * Saves these settings into the given world directory.
   */
  public void save(File world_dir) {
    File file = new File(world_dir, FILE_NAME);
    try (Writer w = new OutputStreamWriter(Files.newOutputStream(file.toPath()), StandardCharsets.UTF_8)) {
      GSON.toJson(this, w);
    } catch (IOException | RuntimeException e) {
      System.err.println("Failed to save " + file + ": " + e);
    }
  }
}
