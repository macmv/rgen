// # only v12 #

package net.macmv.rgen.world;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;
import net.macmv.rgen.rust.RustGenerator;
import net.minecraft.entity.passive.EntityVillager;
import net.minecraft.init.Blocks;
import net.minecraft.nbt.NBTTagCompound;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.ChunkPos;
import net.minecraft.world.World;
import net.minecraft.world.gen.structure.MapGenStructureIO;
import net.minecraft.world.gen.structure.MapGenVillage;
import net.minecraft.world.gen.structure.StructureBoundingBox;
import net.minecraft.world.gen.structure.StructureComponent;
import net.minecraft.world.gen.structure.StructureStart;
import net.minecraft.world.gen.structure.StructureVillagePieces;
import net.minecraft.world.gen.structure.template.TemplateManager;
import net.minecraftforge.registries.GameData;
import net.minecraftforge.fml.common.registry.VillagerRegistry;

public class RGenVillageGenerator extends MapGenVillage {
  private static final int SPACING = 32;
  private static final int SALT = 10387312;
  private long plannedChunk;
  private int[] plan;

  public static void register() {
    MapGenStructureIO.registerStructure(Start.class, "RGenVillageStart1");
    MapGenStructureIO.registerStructureComponent(Piece.class, "RGenVillagePiece1");
  }

  @Override public String getStructureName() { return "RGenVillage1"; }

  @Override protected boolean canSpawnStructureAtCoords(int x, int z) {
    long key = ChunkPos.asLong(x, z);
    if (structureMap.containsKey(key)) return true;
    int regionX = Math.floorDiv(x, SPACING);
    int regionZ = Math.floorDiv(z, SPACING);
    Random site = new Random(world.getSeed() + regionX * 341873128712L + regionZ * 132897987541L + SALT);
    if (regionX * SPACING + site.nextInt(SPACING - 8) != x ||
        regionZ * SPACING + site.nextInt(SPACING - 8) != z) return false;
    if (plan == null || plannedChunk != key) {
      plan = RustGenerator.villagePlan(x * 16 + 8, z * 16 + 8);
      plannedChunk = key;
    }
    if (plan.length != 24) return false;
    // An old, already-generated chunk has missed Rust's primer pass.
    // Only start a new village if its entire footprint can still be built.
    for (int i = 0; i < plan.length; i += 6) {
      for (int cx = plan[i] >> 4; cx <= plan[i+3] >> 4; cx++) {
        for (int cz = plan[i+2] >> 4; cz <= plan[i+5] >> 4; cz++) {
          if (world.isChunkGeneratedAt(cx, cz)) return false;
        }
      }
    }
    return true;
  }

  @Override protected StructureStart getStructureStart(int x, int z) {
    return new Start(world, rand, x, z, plan);
  }

  @Override public BlockPos getNearestStructurePos(World w, BlockPos pos, boolean unexplored) {
    initializeStructureData(w);
    return super.getNearestStructurePos(w, pos, unexplored);
  }

  void render(char[] primer, int cx, int cz) {
    // All v1 original pieces are within one chunk of the start on each axis.
    for (int x = cx - 1; x <= cx + 1; x++) {
      for (int z = cz - 1; z <= cz + 1; z++) {
        StructureStart start = structureMap.get(ChunkPos.asLong(x, z));
        if (start == null) continue;
        for (StructureComponent c : start.getComponents()) {
          if (c instanceof Piece && c.getBoundingBox().intersectsWith(cx*16, cz*16, cx*16+15, cz*16+15)) {
            ((Piece)c).render(primer, cx, cz);
          }
        }
      }
    }
  }

  public static class Start extends StructureStart {
    public Start() {}

    Start(World w, Random random, int x, int z, int[] boxes) {
      super(x, z);
      Random colors = new Random(w.getSeed() ^ (x * 341873128712L + z * 132897987541L));
      for (int i = 0; i < 3; i++) {
        components.add(new Piece(i, new StructureBoundingBox(Arrays.copyOfRange(boxes, i*6, i*6+6)),
            i == 0 ? -1 : colors.nextInt(16)));
      }
      StructureBoundingBox lot = new StructureBoundingBox(Arrays.copyOfRange(boxes, 18, 24));
      addEngineer(w, random, lot);
      // Add the floor after the engineer has checked this lot for collisions.
      components.add(new Piece(3, lot, colors.nextInt(16)));
      updateBoundingBox();
    }

    private void addEngineer(World w, Random random, StructureBoundingBox lot) {
      List<StructureVillagePieces.PieceWeight> weights = new ArrayList<>();
      VillagerRegistry.addExtraVillageComponents(weights, random, 0);
      weights.removeIf(p -> p == null || p.villagePiecesLimit <= 0 || p.villagePieceWeight <= 0);
      for (StructureVillagePieces.PieceWeight weight : weights) {
        // The v1 external lot supports the independent IE house. Other pieces may need children.
        if (!weight.villagePieceClass.getName().equals("blusunrize.immersiveengineering.common.world.VillageEngineersHouse")) continue;
        StructureVillagePieces.Start context = new StructureVillagePieces.Start(w.getBiomeProvider(), 0, random,
            getChunkPosX()*16+8, getChunkPosZ()*16+8, weights, 0);
        StructureComponent house = VillagerRegistry.getVillageComponent(weight, context, components, random,
            lot.minX+3, lot.minY+2, lot.maxZ, EnumFacing.NORTH, 1);
        if (house == null) return;
        StructureBoundingBox b = house.getBoundingBox();
        if (b.minX < lot.minX || b.maxX > lot.maxX || b.minZ < lot.minZ || b.maxZ > lot.maxZ ||
            StructureComponent.findIntersecting(components, b) != null) return;
        components.add(house);
        weight.villagePiecesSpawned++;
        return;
      }
    }
  }

  public static class Piece extends StructureComponent {
    private int kind;
    private boolean resident;
    private int floorColor = -1;

    public Piece() {}

    Piece(int kind, StructureBoundingBox box, int floorColor) {
      this.kind = kind;
      this.floorColor = floorColor;
      boundingBox = box;
    }

    void render(char[] primer, int cx, int cz) {
      int door = GameData.getBlockStateIDMap().get(Blocks.OAK_DOOR.getStateFromMeta(0)) & ~15;
      int floor = floorColor < 0 ? -1 : GameData.getBlockStateIDMap().get(Blocks.CONCRETE.getStateFromMeta(floorColor));
      RustGenerator.villagePiece(primer, kind, boundingBox.toNBTTagIntArray().getIntArray(), cx, cz, door, floor);
    }

    @Override protected void writeStructureToNBT(NBTTagCompound tag) {
      tag.setInteger("Kind", kind);
      if (floorColor >= 0) tag.setInteger("FloorColor", floorColor);
      tag.setBoolean("Resident", resident);
    }

    @Override protected void readStructureFromNBT(NBTTagCompound tag, TemplateManager manager) {
      kind = tag.getInteger("Kind");
      floorColor = tag.hasKey("FloorColor") ? tag.getInteger("FloorColor") : -1;
      resident = tag.getBoolean("Resident");
    }

    @Override public boolean addComponentParts(World w, Random random, StructureBoundingBox window) {
      BlockPos pos = new BlockPos(boundingBox.minX+2, boundingBox.minY+3, boundingBox.minZ+2);
      if ((kind == 1 || kind == 2) && !resident && window.isVecInside(pos)) {
        EntityVillager villager = new EntityVillager(w);
        villager.setLocationAndAngles(pos.getX()+0.5, pos.getY(), pos.getZ()+0.5, 0, 0);
        villager.onInitialSpawn(w.getDifficultyForLocation(pos), null);
        resident = w.spawnEntity(villager);
      }
      return true;
    }
  }
}
