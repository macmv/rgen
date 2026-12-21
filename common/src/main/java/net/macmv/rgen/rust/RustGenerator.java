// # only v12 #

package net.macmv.rgen.rust;

import net.macmv.rgen.RGen;
import net.macmv.rgen.block.RBlocks;
import net.minecraft.block.Block;
import net.minecraft.block.state.IBlockState;
import net.minecraft.client.Minecraft;
import net.minecraft.entity.player.EntityPlayerMP;
import net.minecraft.network.play.server.SPacketPlayerAbilities;
import net.minecraft.server.integrated.IntegratedServer;
import net.minecraft.util.ResourceLocation;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.text.TextComponentString;
import net.minecraft.util.text.TextFormatting;
import net.minecraft.world.World;
import net.minecraft.world.WorldServer;
import net.minecraft.world.biome.Biome;
import net.minecraft.world.chunk.storage.RegionFileCache;
import net.minecraft.world.storage.ThreadedFileIOBase;
import net.minecraft.world.storage.WorldInfo;
import net.minecraftforge.common.DimensionManager;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;
import net.minecraftforge.registries.GameData;

import java.io.File;

public class RustGenerator {
  private static native void init_world(long seed, String world_dir);
  private static native void init();
  private static native int reload_generator(String world_dir);
  private static native void build_chunk(char[] data, short[] surfaces, int x, int z);
  private static native void build_biomes(byte[] data, byte[] mountainBiomes, int x, int z);
  private static native void build_biomes_region(byte[] data, int cellX, int cellZ, int width, int height);
  private static native String[] debug_info(int x, int y, int z, int overlay);
  private static native String get_biome_name_at(int x, int y, int z);
  private static native byte get_biome_at(int x, int z);
  private static native OwnedLog wait_for_log();

  // The settings being edited. Persisted into the world directory by the settings screen.
  public static DevSettings dev_settings = new DevSettings();
  // The dev settings the current generator was created with.
  public static DevSettings applied_dev_settings = new DevSettings();

  // Helpers for the rust code.

  // Block name to block ID. This does not include the 4 metadata bits.
  private static int block_name_to_id(String name) {
    Block block = RBlocks.byName(name);
    if (block == null) {
      return 0;
    }

    return GameData.getBlockStateIDMap().get(block.getDefaultState()) >> 4;
  }

  // Block name to block ID. This does not include the 4 metadata bits.
  private static String block_id_to_name(int id) {
    return Block.REGISTRY.getObjectById(id).getRegistryName().toString();
  }

  // Returns the maximum block ID (not state ID).
  private static int max_block_id() {
    // This is real dumb, but this is only called once on load.
    int max = 0;
    for (Block block : Block.REGISTRY) {
      int id = Block.getIdFromBlock(block);
      if (id > max) {
        max = id;
      }
    }
    return max;
  }

  // Default metadata of a block.
  private static int lookup_default_meta(int id) {
    Block block = Block.getBlockById(id);
    return GameData.getBlockStateIDMap().get(block.getDefaultState()) & 0x0f;
  }

  // The properties of a block.
  private static PropType[] lookup_block_prop_types(int id) {
    Block block = Block.getBlockById(id);
    return PropType.lookup(block);
  }

  // A mapping from metadatas to property maps.
  private static PropMap[] lookup_block_prop_values(int id) {
    Block block = Block.getBlockById(id);
    return PropMap.lookup(block);
  }

  private static int biome_name_to_id(String name) {
    Biome biome = Biome.REGISTRY.getObject(new ResourceLocation(name));
    if (biome == null) {
      return 0;
    }

    return Biome.getIdForBiome(biome);
  }

  private static void print_warnings(String name) {
    Minecraft.getMinecraft().player.sendMessage(new TextComponentString(name + "\n\n" + TextFormatting.YELLOW + "Reload successful."));
  }

  private static void print_errors(String name) {
    Minecraft.getMinecraft().player.sendMessage(new TextComponentString(name + "\n\n" + TextFormatting.RED + "Failed to reload."));
  }

  private static short get_block(int dim, int x, int y, int z) {
    BlockPos pos = new BlockPos(x, y, z);
    World world = Minecraft.getMinecraft().getIntegratedServer().getWorld(dim);
    IBlockState state = world.getBlockState(pos);
    int meta = state.getBlock().getMetaFromState(state);
    int id = Block.getIdFromBlock(state.getBlock());
    return (short) ((id << 4) | meta);
  }

  private static void set_block(int dim, int x, int y, int z, short block) {
    BlockPos pos = new BlockPos(x, y, z);
    World world = Minecraft.getMinecraft().getIntegratedServer().getWorld(dim);
    world.setBlockState(pos, Block.getBlockById(block >> 4).getStateFromMeta(block & 15));
  }

  private static boolean active = false;

  public static void init(long seed, File world_dir) {
    if (!active) {
      NativeLoader.load();
      init();
      spawn_logging_thread();
    }
    active = true;
    // Rust reads the same file in `init_world`, so this is exactly what it applies.
    dev_settings = DevSettings.load(world_dir);
    applied_dev_settings = dev_settings.copy();
    init_world(seed, world_dir.getAbsolutePath());
  }

  // Spawn this thread in java, so that we can actually call out to log4j once we get a message.
  // Then, we rely on rust to block before getting messages in a loop.
  private static void spawn_logging_thread() {
    Thread t = new Thread(() -> {
      while (true) {
        OwnedLog msg = wait_for_log();
        if (msg != null) {
          RGen.LOG.log(msg.getLevel(), msg.message);
        }
      }
    });
    t.setName("RGen");
    t.setDaemon(true);
    t.start();
  }

  @SideOnly(Side.CLIENT)
  public static void reload() {
    if (NativeLoader.isBundled()) {
      Minecraft.getMinecraft().player.sendMessage(new TextComponentString(TextFormatting.RED + "Hot reload is only available in dev builds."));
      return;
    }

    IntegratedServer server = Minecraft.getMinecraft().getIntegratedServer();
    File world_dir = server.getWorld(0).getSaveHandler().getWorldDirectory();

    int res = reload_generator(world_dir.getAbsolutePath());
    if (res == 0) {
      // The generator was re-created from the saved settings, so lock them in.
      applied_dev_settings = DevSettings.load(world_dir);
      int dimension = 0;

      Minecraft minecraft = Minecraft.getMinecraft();
      minecraft.player.sendMessage(new TextComponentString(TextFormatting.YELLOW + "Regenerating world..."));

      // Load the nether, then load the overworld. This makes sure to re-create the world correctly.
      // System.out.println("[0]: Sending the player to the nether.");
      // server.getEntityFromUuid(minecraft.player.getUniqueID()).changeDimension(-1);

      System.out.println("[1]: Unloading all chunks.");

      // Step 1: Lookup the region files.
      WorldServer prevworld = server.getWorld(dimension);
      File save = prevworld.getChunkSaveLocation();
      File region = new File(save, "region");

      // Validate and finish pending writes while the old world is still attached.
      // A missing region directory is normal after buildRgen or before the first save.
      if (prevworld.playerEntities.isEmpty()) {
        print_errors("Cannot reload without a player in the overworld.");
        return;
      }
      EntityPlayerMP player = (EntityPlayerMP) prevworld.playerEntities.iterator().next();
      WorldInfo info = prevworld.getWorldInfo();
      try {
        prevworld.getChunkProvider().flushToDisk();
        ThreadedFileIOBase.getThreadedIOInstance().waitForFinish();
        RegionFileCache.clearRegionFileReferences();
        File[] files = region.exists() ? region.listFiles() : new File[0];
        if (files == null) {
          print_errors("Cannot read region directory: " + region);
          return;
        }
        for (File f : files) {
          if (f.isFile() && f.getName().endsWith(".mca") && !f.delete()) {
            print_errors("Cannot remove region file: " + f);
            return;
          }
        }
      } catch (InterruptedException e) {
        Thread.currentThread().interrupt();
        print_errors("Reload interrupted while waiting for chunk saves.");
        return;
      }

      // Detach only after file operations succeed. Restore the old world if
      // recreation fails, so the next server tick never sees a missing overworld.
      DimensionManager.setWorld(dimension, null, server);
      try {
        server.loadAllWorlds(server.getFolderName(), server.getWorldName(), info.getSeed(), info.getTerrainType(), info.getGeneratorOptions());
      } catch (RuntimeException e) {
        DimensionManager.setWorld(dimension, prevworld, server);
        RGen.LOG.error("Could not recreate the world during reload", e);
        print_errors("Could not recreate the world; restart Minecraft before retrying.");
        return;
      }
      WorldServer overworld = server.getWorld(dimension);

      // This updates all the other things (players, the player list, the player chunk map, etc)
      // to use the new world.
      prevworld.removeEntityDangerously(player);
      player.isDead = false; // removeEntityDangerously sets `isDead` to true.
      player.setWorld(overworld);

      // `preparePlayer` removes the player from the old chunk map, among other things.
      server.getPlayerList().preparePlayer(player, prevworld);
      player.connection.setPlayerLocation(player.posX, player.posY, player.posZ, player.rotationYaw, player.rotationPitch);
      player.interactionManager.setWorld(overworld);
      player.connection.sendPacket(new SPacketPlayerAbilities(player.capabilities));
      server.getPlayerList().updateTimeAndWeatherForPlayer(player, overworld);
      server.getPlayerList().syncPlayerInventory(player);

      overworld.getPlayerChunkMap().addPlayer(player);
      overworld.spawnEntity(player);

      // Step 5: Reload the chunks on the client.
      minecraft.addScheduledTask(() -> {
        minecraft.renderGlobal.loadRenderers();
        minecraft.player.sendMessage(new TextComponentString(TextFormatting.YELLOW + "Regenerated world."));
      });
    }
  }

  public static boolean isActive() {
    return active;
  }

  public static String[] getDebugInfo(int x, int y, int z) {
    return debug_info(x, y, z, 0);
  }
  public static String[] getDebugOverlay(int x, int y, int z) {
    return debug_info(x, y, z, 1);
  }
  public static String getBiomeAt(int x, int y, int z) {
    return get_biome_name_at(x, y, z);
  }

  public static void make_chunk(char[] data, short[] surfaces, int x, int z) {
    build_chunk(data, surfaces, x, z);
  }
  public static void make_biomes(byte[] biomes, byte[] mountainBiomes, int x, int z) {
    build_biomes(biomes, mountainBiomes, x, z);
  }
  public static void make_biomes_region_4x4(byte[] biomes, int cellX, int cellZ, int width, int height) {
    build_biomes_region(biomes, cellX, cellZ, width, height);
  }
  public static byte biome_id_at(int x, int z) {
    return get_biome_at(x, z);
  }
}
