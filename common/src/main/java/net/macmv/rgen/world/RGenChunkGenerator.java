// # only v12 #

package net.macmv.rgen.world;

import net.macmv.rgen.rust.RustGenerator;
import net.minecraft.block.BlockFalling;
import net.minecraft.entity.EnumCreatureType;
import net.minecraft.init.Blocks;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.ChunkPos;
import net.minecraft.world.World;
import net.minecraft.world.WorldEntitySpawner;
import net.minecraft.world.biome.Biome;
import net.minecraft.world.chunk.Chunk;
import net.minecraft.world.chunk.ChunkPrimer;
import net.minecraft.world.gen.ChunkGeneratorOverworld;
import net.minecraft.world.gen.feature.WorldGenDungeons;
import net.minecraftforge.event.ForgeEventFactory;
import net.minecraftforge.event.terraingen.PopulateChunkEvent;
import net.minecraftforge.event.terraingen.TerrainGen;

import java.lang.reflect.Field;
import java.util.Collections;
import java.util.List;
import java.util.Random;

public class RGenChunkGenerator extends ChunkGeneratorOverworld {
  // Temporary coverage preview for the Sub-Arctic climate test.
  private static final boolean TEST_SNOW_COVERAGE = true;
  private static final int MIN_MOUNTAIN_SNOW_Y = 112;

  private final World world;
  private final Random rand;
  private final VanillaDecorator vanillaDecorator = new VanillaDecorator();

  public RGenChunkGenerator(World world) {
    super(world, world.getSeed(), false, "");
    this.world = world;
    this.rand = new Random(world.getSeed());

    RustGenerator.init(world.getSeed(), world.getSaveHandler().getWorldDirectory());
  }

  @Override
  public Chunk generateChunk(int x, int z) {
    ChunkPrimer primer = new ChunkPrimer();

    short[] surfaces = new short[256];
    build_rust_chunk(primer, surfaces, x, z);

    this.vanillaDecorator.generate(world, x, z, primer);

    Chunk chunk = new Chunk(this.world, primer, x, z);

    byte[] biomes = chunk.getBiomeArray();
    byte[] mountainBiomes = new byte[256];
    RustGenerator.make_biomes(biomes, mountainBiomes, x, z);
    applyMountainSnowBiomes(biomes, mountainBiomes, surfaces, x, z);

    chunk.generateSkylightMap();
    return chunk;
  }

  private void applyMountainSnowBiomes(byte[] biomes, byte[] mountainBiomes, short[] surfaces, int x, int z) {
    BlockPos.MutableBlockPos pos = new BlockPos.MutableBlockPos();
    for (int i = 0; i < biomes.length; ++i) {
      int snowY = surfaces[i] + 1;
      if (mountainBiomes[i] == -1 || snowY < MIN_MOUNTAIN_SNOW_Y || snowY > 255) {
        continue;
      }
      pos.setPos(x * 16 + (i & 15), snowY, z * 16 + (i >> 4));
      Biome current = Biome.getBiome(Byte.toUnsignedInt(biomes[i]));
      Biome mountain = Biome.getBiome(Byte.toUnsignedInt(mountainBiomes[i]));
      if (current != null && mountain != null
          && current.getTemperature(pos) >= 0.15F && mountain.getTemperature(pos) < 0.15F) {
        biomes[i] = mountainBiomes[i];
      }
    }
  }

  private void build_rust_chunk(ChunkPrimer primer, short[] surfaces, int x, int z) {
    try {
      // FIXME: Use an access transformer instead.
      Field dataField;
      try {
        dataField = ChunkPrimer.class.getDeclaredField("field_177860_a");
      } catch (NoSuchFieldException e) {
        dataField = ChunkPrimer.class.getDeclaredField("data");
      }
      dataField.setAccessible(true);

      char[] data = (char[]) dataField.get(primer);
      RustGenerator.make_chunk(data, surfaces, x, z);
    } catch (NoSuchFieldException | IllegalAccessException e) {
      throw new RuntimeException(e);
    }
  }

  @Override
  public List<Biome.SpawnListEntry> getPossibleCreatures(EnumCreatureType creatureType, BlockPos pos) {
    return Collections.emptyList();
  }

  @Override
  public void populate(int x, int z) {
    long startTime = System.nanoTime();

    BlockFalling.fallInstantly = true;
    int i = x * 16;
    int j = z * 16;
    BlockPos blockpos = new BlockPos(i, 0, j);
    Biome biome = this.world.getBiome(blockpos.add(16, 0, 16));
    this.rand.setSeed(this.world.getSeed());
    long k = this.rand.nextLong() / 2L * 2L + 1L;
    long l = this.rand.nextLong() / 2L * 2L + 1L;
    this.rand.setSeed((long) x * k + (long) z * l ^ this.world.getSeed());
    boolean flag = false;
    ChunkPos chunkpos = new ChunkPos(x, z);

    ForgeEventFactory.onChunkPopulate(true, this, this.world, this.rand, x, z, flag);

    this.vanillaDecorator.decorate(this.world, this.rand, chunkpos);

    if (TerrainGen.populate(this, this.world, this.rand, x, z, flag, PopulateChunkEvent.Populate.EventType.DUNGEON)) {
      // dungeonChance is 8
      for (int j2 = 0; j2 < 8; ++j2) {
        int i3 = this.rand.nextInt(16) + 8;
        int l3 = this.rand.nextInt(256);
        int l1 = this.rand.nextInt(16) + 8;
        (new WorldGenDungeons()).generate(this.world, this.rand, blockpos.add(i3, l3, l1));
      }
    }

    // biome.decorate(this.world, this.rand, new BlockPos(i, 0, j));

    if (TerrainGen.populate(this, this.world, this.rand, x, z, flag, PopulateChunkEvent.Populate.EventType.ANIMALS)) {
      WorldEntitySpawner.performWorldGenSpawning(this.world, biome, i + 8, j + 8, 16, 16, this.rand);
    }

    if (TEST_SNOW_COVERAGE
        && TerrainGen.populate(this, this.world, this.rand, x, z, flag, PopulateChunkEvent.Populate.EventType.ICE)) {
      // Use the vanilla population offset, after terrain and decorations are in place.
      BlockPos origin = blockpos.add(8, 0, 8);
      for (int dx = 0; dx < 16; ++dx) {
        for (int dz = 0; dz < 16; ++dz) {
          BlockPos surface = this.world.getPrecipitationHeight(origin.add(dx, 0, dz));
          if (this.world.canSnowAt(surface, true)) {
            this.world.setBlockState(surface, Blocks.SNOW_LAYER.getDefaultState(), 2);
          }
        }
      }
    }

    ForgeEventFactory.onChunkPopulate(false, this, this.world, this.rand, x, z, flag);

    BlockFalling.fallInstantly = false;

    long endTime = System.nanoTime();
    long duration = (endTime - startTime);
    // System.out.println("chunk took " + (float) duration / 1_000_000f + " millis");
  }
}
