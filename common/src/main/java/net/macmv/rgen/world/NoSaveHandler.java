// # only v12 #

package net.macmv.rgen.world;

import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.nbt.NBTTagCompound;
import net.minecraft.util.datafix.DataFixer;
import net.minecraft.world.MinecraftException;
import net.minecraft.world.WorldProvider;
import net.minecraft.world.chunk.Chunk;
import net.minecraft.world.chunk.storage.AnvilChunkLoader;
import net.minecraft.world.chunk.storage.IChunkLoader;
import net.minecraft.world.chunk.storage.AnvilSaveHandler;
import net.minecraft.world.storage.ISaveHandler;
import net.minecraft.world.storage.WorldInfo;

import java.io.File;

/**
 * A save handler that never writes to disk, and never loads a chunk from disk. Every chunk is
 * generated fresh. This is only used for local development, so that old terrain can never leak
 * back into a world after the generator changes.
 * <p>
 * This has to extend the vanilla {@link AnvilSaveHandler}, as forge casts the save handler (and the
 * player data and chunk loader it hands out) to the vanilla classes. Reading level info and player
 * data still works as usual, so a world can still be opened.
 */
public class NoSaveHandler extends AnvilSaveHandler {
  public NoSaveHandler(ISaveHandler inner, DataFixer fixer) {
    super(inner.getWorldDirectory().getParentFile(), inner.getWorldDirectory().getName(), true, fixer);
  }

  @Override
  public void checkSessionLock() throws MinecraftException {
    // Nothing is written, so there is nothing to lock.
  }

  @Override
  public IChunkLoader getChunkLoader(WorldProvider provider) {
    // The location is only ever reported (`WorldServer.getChunkSaveLocation`), never read or written.
    File dir = getWorldDirectory();
    String folder = provider.getSaveFolder();
    return new NoChunkLoader(folder == null ? dir : new File(dir, folder));
  }

  @Override
  public void saveWorldInfoWithPlayer(WorldInfo info, NBTTagCompound player) {}

  @Override
  public void saveWorldInfo(WorldInfo info) {}

  @Override
  public void writePlayerData(EntityPlayer player) {}

  @Override
  public void flush() {}

  @Override
  public File getMapFileFromName(String name) {
    // `MapStorage` treats a null file as "nothing to read or write".
    return null;
  }

  /** A chunk loader that has no chunks, and drops everything it is asked to save. */
  public static class NoChunkLoader extends AnvilChunkLoader {
    public NoChunkLoader(File location) {
      super(location, null);
    }

    @Override
    public Chunk loadChunk(net.minecraft.world.World world, int x, int z) throws java.io.IOException {
      return null;
    }

    @Override
    public void saveChunk(net.minecraft.world.World world, Chunk chunk) throws MinecraftException, java.io.IOException {}

    @Override
    public void saveExtraChunkData(net.minecraft.world.World world, Chunk chunk) {}

    @Override
    public void chunkTick() {}

    @Override
    public void flush() {}

    // Forge's `ChunkProviderServer` checks `instanceof AnvilChunkLoader`, and then calls these
    // instead of `loadChunk`. The vanilla versions open (and create) region files, so each one
    // needs to be overridden.
    @Override
    public boolean chunkExists(net.minecraft.world.World world, int x, int z) {
      return false;
    }

    @Override
    public Object[] loadChunk__Async(net.minecraft.world.World world, int x, int z) throws java.io.IOException {
      return null;
    }

    @Override
    public void loadEntities(net.minecraft.world.World world, NBTTagCompound nbt, Chunk chunk) {}

    @Override
    public boolean writeNextIO() {
      return false;
    }

    @Override
    public int getPendingSaveCount() {
      return 0;
    }

    @Override
    public boolean isChunkGeneratedAt(int x, int z) {
      return false;
    }
  }
}
