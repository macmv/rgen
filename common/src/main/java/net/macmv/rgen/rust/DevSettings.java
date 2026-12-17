package net.macmv.rgen.rust;

// Settings that are only used in dev mode. Each field is read by the JNI code.
public class DevSettings {
  public String climate_type_override = null;
  public String geographic_type_override = null;

  public static final String[] CLIMATE_TYPES = {
    "ice_cap", "tundra", "sub_arctic", "cool_temperate", "dry_temperate", "warm_temperate",
    "wet_temperate", "mediterranean", "monsoon", "savanna", "hot_desert", "bad_lands", "tropical",
    "debug_climate",
  };
  public static final String[] GEOGRAPHIC_TYPES = {
    "mushroom_island", "ocean", "beach", "canyon", "river", "standard", "hills", "mountains",
  };

  public DevSettings copy() {
    DevSettings s = new DevSettings();
    s.climate_type_override = climate_type_override;
    s.geographic_type_override = geographic_type_override;
    return s;
  }
}
