// # only v12 #

package net.macmv.rgen.world;

import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.nbt.NBTTagCompound;
import net.minecraft.world.MinecraftException;
import net.minecraft.world.WorldProvider;
import net.minecraft.world.chunk.Chunk;
import net.minecraft.world.chunk.storage.AnvilChunkLoader;
import net.minecraft.world.chunk.storage.IChunkLoader;
import net.minecraft.world.gen.structure.template.TemplateManager;
import net.minecraft.world.storage.IPlayerFileData;
import net.minecraft.world.storage.ISaveHandler;
import net.minecraft.world.storage.WorldInfo;

import java.io.File;

/**
 * Wraps a save handler so that nothing is ever written to disk, and no chunk is ever loaded from
 * disk. Every chunk is generated fresh. This is only used for local development, so that old
 * terrain can never leak back into a world after the generator changes.
 *
 * Reading level info and player data is passed through to the wrapped handler, so a world can still
 * be opened.
 */
public class NoSaveHandler implements ISaveHandler {
  private final ISaveHandler inner;

  public NoSaveHandler(ISaveHandler inner) {
    this.inner = inner;
  }

  @Override
  public WorldInfo loadWorldInfo() {
    return inner.loadWorldInfo();
  }

  @Override
  public void checkSessionLock() throws MinecraftException {
    // Nothing is written, so there is nothing to lock.
  }

  @Override
  public IChunkLoader getChunkLoader(WorldProvider provider) {
    // `WorldServer.getChunkSaveLocation` casts the loader to `AnvilChunkLoader`, so this has to be
    // one. The location is only ever reported, never read or written.
    File dir = inner.getWorldDirectory();
    String folder = provider.getSaveFolder();
    return new NoChunkLoader(folder == null ? dir : new File(dir, folder));
  }

  @Override
  public void saveWorldInfoWithPlayer(WorldInfo info, NBTTagCompound player) {}

  @Override
  public void saveWorldInfo(WorldInfo info) {}

  @Override
  public IPlayerFileData getPlayerNBTManager() {
    IPlayerFileData data = inner.getPlayerNBTManager();
    return new IPlayerFileData() {
      @Override
      public void writePlayerData(EntityPlayer player) {}

      @Override
      public NBTTagCompound readPlayerData(EntityPlayer player) {
        return data.readPlayerData(player);
      }

      @Override
      public String[] getAvailablePlayerDat() {
        return data.getAvailablePlayerDat();
      }
    };
  }

  @Override
  public void flush() {}

  @Override
  public File getWorldDirectory() {
    return inner.getWorldDirectory();
  }

  @Override
  public File getMapFileFromName(String name) {
    // `MapStorage` treats a null file as "nothing to read or write".
    return null;
  }

  @Override
  public TemplateManager getStructureTemplateManager() {
    return inner.getStructureTemplateManager();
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

    @Override
    public boolean isChunkGeneratedAt(int x, int z) {
      return false;
    }
  }
}
