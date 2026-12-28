package net.macmv.rgen.item;

import net.macmv.rgen.RGen;
import net.macmv.rgen.block.*;
import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.client.renderer.block.model.ModelResourceLocation;
import net.minecraft.item.Item;
import net.minecraft.item.ItemBlock;
import net.minecraft.item.ItemDoor;
import net.minecraft.item.ItemMultiTexture;
import net.minecraft.item.ItemSlab;
import net.minecraft.item.ItemSeeds;
import net.minecraft.item.ItemStack;
import net.minecraft.init.Blocks;
import net.minecraft.util.ResourceLocation;
import net.minecraftforge.client.model.ModelLoader;
import net.minecraftforge.registries.IForgeRegistry;

import java.util.HashSet;
import java.util.Set;

public class RItems {
  private static final Set<Item> items = new HashSet<>();

  // public static final Item THATCH_ROOF = registerBlockItem(RBlocks.THATCH_ROOF);
  public static final Item DEEP_SNOW = registerBlockItem(RBlocks.DEEP_SNOW, new DeepSnowItem(RBlocks.DEEP_SNOW).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item DERP_DOG = registerBlockItem(RBlocks.DERP_DOG);
  public static final Item LOG = registerBlockItem(RBlocks.LOG, new ItemMultiTexture(RBlocks.LOG, RBlocks.LOG, ty -> LogType.fromMeta(ty.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item LOG2 = registerBlockItem(RBlocks.LOG2, new ItemMultiTexture(RBlocks.LOG2, RBlocks.LOG2, it -> LogType.groupTwoFromMeta(it.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item MOSSY_STUMP = registerBlockItem(RBlocks.MOSSY_STUMP, new ItemMultiTexture(
      RBlocks.MOSSY_STUMP, RBlocks.MOSSY_STUMP, stack -> MossyLogBlock.LogType.fromMeta(stack.getMetadata()).name) {
    @Override
    public void getSubItems(net.minecraft.creativetab.CreativeTabs tab, net.minecraft.util.NonNullList<ItemStack> items) {
      // Preserve old item stacks without advertising a legacy block item.
    }
  }.setCreativeTab(null));

  public static final Item LEAVES = registerBlockItem(RBlocks.LEAVES, new ItemMultiTexture(RBlocks.LEAVES, RBlocks.LEAVES, ty -> LogType.fromMeta(ty.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item LEAVES2 = registerBlockItem(RBlocks.LEAVES2, new ItemMultiTexture(RBlocks.LEAVES2, RBlocks.LEAVES2, it -> LogType.groupTwoFromMeta(it.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item LEAVES3 = registerBlockItem(RBlocks.LEAVES3, new ItemMultiTexture(RBlocks.LEAVES3, RBlocks.LEAVES3, it -> LogType.fromMeta(it.getMetadata() + LogType.ASPEN.meta).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));

  public static final Item SAPLING = registerBlockItem(RBlocks.SAPLING, new ItemMultiTexture(RBlocks.SAPLING, RBlocks.SAPLING, it -> LogType.fromMeta(it.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item BURNED_TREE_SAPLING = registerBlockItem(RBlocks.BURNED_TREE_SAPLING).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
  public static final Item SAPLING2 = registerBlockItem(RBlocks.SAPLING2, new ItemMultiTexture(RBlocks.SAPLING2, RBlocks.SAPLING2, it -> LogType.fromMeta(it.getMetadata() + 8).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  public static final Item RED_POLYPORE = registerBlockItem(RBlocks.RED_POLYPORE);

  public static final Item FLOWER = registerBlockItem(RBlocks.FLOWER, new ItemMultiTexture(RBlocks.FLOWER, RBlocks.FLOWER, it -> FlowerBlock.FlowerType.fromMeta(it.getMetadata()).name).setCreativeTab(RCreativeTabs.DECORATIONS));

  public static final Item PLANKS = registerBlockItem(RBlocks.PLANKS, new ItemMultiTexture(RBlocks.PLANKS, RBlocks.PLANKS, ty -> LogType.fromMeta(ty.getMetadata()).name).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  // #v12-start
  public static final Item PLANK_SLAB = registerBlockItem(RBlocks.PLANK_SLAB, new ItemSlab(RBlocks.PLANK_SLAB, (net.minecraft.block.BlockSlab) RBlocks.PLANK_SLAB, (net.minecraft.block.BlockSlab) RBlocks.PLANK_DOUBLE_SLAB).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS));
  // #v12-end
  /* #fabric: public static final Item PLANK_SLAB = registerBlockItem(RBlocks.PLANK_SLAB); */

  public static final Item FIR_FENCE = registerBlockItem(RBlocks.FIR_FENCE);
  public static final Item PALM_FENCE = registerBlockItem(RBlocks.PALM_FENCE);
  public static final Item CHERRY_FENCE = registerBlockItem(RBlocks.CHERRY_FENCE);
  public static final Item CEDAR_FENCE = registerBlockItem(RBlocks.CEDAR_FENCE);
  public static final Item MANGROVE_FENCE = registerBlockItem(RBlocks.MANGROVE_FENCE);
  public static final Item LAVENDER_TREE_FENCE = registerBlockItem(RBlocks.LAVENDER_TREE_FENCE);
  public static final Item DEAD_FENCE = registerBlockItem(RBlocks.DEAD_FENCE);
  public static final Item BURNED_TREE_FENCE = registerBlockItem(RBlocks.BURNED_TREE_FENCE);

  public static final Item FIR_FENCE_GATE = registerBlockItem(RBlocks.FIR_FENCE_GATE);
  public static final Item PALM_FENCE_GATE = registerBlockItem(RBlocks.PALM_FENCE_GATE);
  public static final Item CHERRY_FENCE_GATE = registerBlockItem(RBlocks.CHERRY_FENCE_GATE);
  public static final Item CEDAR_FENCE_GATE = registerBlockItem(RBlocks.CEDAR_FENCE_GATE);
  public static final Item MANGROVE_FENCE_GATE = registerBlockItem(RBlocks.MANGROVE_FENCE_GATE);
  public static final Item LAVENDER_TREE_FENCE_GATE = registerBlockItem(RBlocks.LAVENDER_TREE_FENCE_GATE);
  public static final Item DEAD_FENCE_GATE = registerBlockItem(RBlocks.DEAD_FENCE_GATE);
  public static final Item BURNED_TREE_FENCE_GATE = registerBlockItem(RBlocks.BURNED_TREE_FENCE_GATE);

  public static final Item LOOSE_ROCK = registerBlockItem(RBlocks.LOOSE_ROCK, new ItemMultiTexture(RBlocks.LOOSE_ROCK, RBlocks.LOOSE_ROCK, ty -> LooseRockBlock.RockSize.fromMeta(ty.getMetadata()).name).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item PLANT = registerBlockItem(RBlocks.PLANT).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item ORANGE_PUMPKIN = registerBlockItem(RBlocks.ORANGE_PUMPKIN).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item GREEN_PUMPKIN = registerBlockItem(RBlocks.GREEN_PUMPKIN, new GreenPumpkinItem(RBlocks.GREEN_PUMPKIN).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item GREEN_PUMPKIN_SEEDS = registerItem("green_pumpkin_seeds", () -> new ItemSeeds(RBlocks.GREEN_PUMPKIN_STEM, Blocks.FARMLAND)).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item OAK_LEAF_LITTER = registerBlockItem(RBlocks.OAK_LEAF_LITTER, new LeafLitterItem(RBlocks.OAK_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item RED_SEASONAL_LEAF_LITTER = registerBlockItem(RBlocks.RED_SEASONAL_LEAF_LITTER, new LeafLitterItem(RBlocks.RED_SEASONAL_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item ORANGE_SEASONAL_LEAF_LITTER = registerBlockItem(RBlocks.ORANGE_SEASONAL_LEAF_LITTER, new LeafLitterItem(RBlocks.ORANGE_SEASONAL_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item YELLOW_SEASONAL_LEAF_LITTER = registerBlockItem(RBlocks.YELLOW_SEASONAL_LEAF_LITTER, new LeafLitterItem(RBlocks.YELLOW_SEASONAL_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item FIR_LEAF_LITTER = registerBlockItem(RBlocks.FIR_LEAF_LITTER, new LeafLitterItem(RBlocks.FIR_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item SPRUCE_LEAF_LITTER = registerBlockItem(RBlocks.SPRUCE_LEAF_LITTER, new LeafLitterItem(RBlocks.SPRUCE_LEAF_LITTER).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item MUSHROOM_CARPET_BROWN = registerBlockItem(RBlocks.MUSHROOM_CARPET_BROWN, new LeafLitterItem(RBlocks.MUSHROOM_CARPET_BROWN).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item SWEET_BERRIES = registerItem("sweet_berries", () -> new BerryItem(RBlocks.SWEET_BERRY_BUSH)).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item BILBERRIES = registerItem("bilberries", () -> new BerryItem(RBlocks.BILBERRY_BUSH)).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item ELDERBERRIES = registerItem("elderberries", () -> new BerryItem(RBlocks.ELDERBERRY_BUSH)).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item SWEET_BERRY_BUSH_BLOCK = registerBlockItem(RBlocks.SWEET_BERRY_BUSH, new HiddenBlockItem(RBlocks.SWEET_BERRY_BUSH));
  public static final Item BILBERRY_BUSH_BLOCK = registerBlockItem(RBlocks.BILBERRY_BUSH, new HiddenBlockItem(RBlocks.BILBERRY_BUSH));
  public static final Item ELDERBERRY_BUSH_BLOCK = registerBlockItem(RBlocks.ELDERBERRY_BUSH, new HiddenBlockItem(RBlocks.ELDERBERRY_BUSH));
  static {
    RBlocks.SWEET_BERRY_BUSH.berries(SWEET_BERRIES);
    RBlocks.BILBERRY_BUSH.berries(BILBERRIES);
    RBlocks.ELDERBERRY_BUSH.berries(ELDERBERRIES);
  }

  // Backported: where vanilla has moss, the items come from vanilla as well.
  //? if !vanilla_moss {
  public static final Item MOSSY_CARPET = registerBlockItem(RBlocks.MOSSY_CARPET);
  public static final Item MOSSY_BLOCK = registerBlockItem(RBlocks.MOSSY_BLOCK);
  //?}
  public static final Item MOSSY_COBBLESTONE_RGEN = registerBlockItem(RBlocks.MOSSY_COBBLESTONE_RGEN);
  public static final Item MOSSY_STONE = registerBlockItem(RBlocks.MOSSY_STONE);
  public static final Item GRAVE_DIRT = registerBlockItem(RBlocks.GRAVE_DIRT);
  public static final Item SCORCHED_DIRT = registerBlockItem(RBlocks.SCORCHED_DIRT);
  public static final Item BAMBOO = registerBlockItem(RBlocks.BAMBOO);
  public static final Item GLOW_VINE = registerBlockItem(RBlocks.GLOW_VINE);
  public static final Item LAVENDER_PLANT = registerBlockItem(RBlocks.LAVENDER_PLANT, new ItemBlock(RBlocks.LAVENDER_PLANT).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item DOUBLE_TALL_LAVENDER_PLANT = registerBlockItem(RBlocks.DOUBLE_TALL_LAVENDER_PLANT, new ItemBlock(RBlocks.DOUBLE_TALL_LAVENDER_PLANT).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item DRIED_GRASS = registerBlockItem(RBlocks.DRIED_GRASS, new DriedGrassItem(RBlocks.DRIED_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item GOLDEN_GRASS = registerBlockItem(RBlocks.GOLDEN_GRASS, new GoldenGrassItem(RBlocks.GOLDEN_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item DUNE_GRASS = registerBlockItem(RBlocks.DUNE_GRASS, new DuneGrassItem((net.macmv.rgen.block.DuneGrassBlock) RBlocks.DUNE_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item SALT_MARSH_GRASS = registerBlockItem(RBlocks.SALT_MARSH_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item SHORT_GRASS = registerBlockItem(RBlocks.SHORT_GRASS, new ItemBlock(RBlocks.SHORT_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS));
  public static final Item LARGE_CACTUS_FLOWER = registerBlockItem(RBlocks.LARGE_CACTUS_FLOWER).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item SMALL_CACTUS_FLOWER = registerBlockItem(RBlocks.SMALL_CACTUS_FLOWER).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item YELLOW_WILDFLOWER_SHRUB = registerBlockItem(RBlocks.YELLOW_WILDFLOWER_SHRUB).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item BASALT = registerBlockItem(RBlocks.BASALT);
  public static final Item PINK_FLOWERBED = registerBlockItem(RBlocks.PINK_FLOWERBED);
  public static final Item HANGING_VINES = registerBlockItem(RBlocks.HANGING_VINES,
      new ItemMultiTexture(RBlocks.HANGING_VINES, RBlocks.HANGING_VINES,
          stack -> HangingVines.Flower.fromMeta(stack.getMetadata()).getName())
          .setCreativeTab(RCreativeTabs.DECORATIONS));


  public static final Item DEAD_DOOR = registerItem("dead_door", new ItemDoor(RBlocks.DEAD_DOOR));
  public static final Item BURNED_TREE_DOOR = registerItem("burned_tree_door", new ItemDoor(RBlocks.BURNED_TREE_DOOR));
  public static final Item MANGROVE_DOOR = registerItem("mangrove_door", new ItemDoor(RBlocks.MANGROVE_DOOR));
  public static final Item BAMBOO_DOOR = registerItem("bamboo_door", new ItemDoor(RBlocks.BAMBOO_DOOR));
  public static final Item CEDAR_DOOR = registerItem("cedar_door", new ItemDoor(RBlocks.CEDAR_DOOR));
  public static final Item CHERRY_DOOR = registerItem("cherry_door", new ItemDoor(RBlocks.CHERRY_DOOR));
  public static final Item FIR_DOOR = registerItem("fir_door", new ItemDoor(RBlocks.FIR_DOOR));
  public static final Item PALM_DOOR = registerItem("palm_door", new ItemDoor(RBlocks.PALM_DOOR));
  public static final Item LAVENDER_TREE_DOOR = registerItem("lavender_tree_door", new ItemDoor(RBlocks.LAVENDER_TREE_DOOR));

  public static final Item DEAD_STAIRS = registerBlockItem(RBlocks.DEAD_STAIRS);
  public static final Item BURNED_TREE_STAIRS = registerBlockItem(RBlocks.BURNED_TREE_STAIRS);
  public static final Item MANGROVE_STAIRS = registerBlockItem(RBlocks.MANGROVE_STAIRS);
  //public static final Item BAMBOO_STAIRS = registerItem("bamboo_stairs", new ItemBlock(RBlocks.BAMBOO_STAIRS));
  public static final Item CEDAR_STAIRS = registerBlockItem(RBlocks.CEDAR_STAIRS);
  public static final Item CHERRY_STAIRS = registerBlockItem(RBlocks.CHERRY_STAIRS);
  public static final Item FIR_STAIRS = registerBlockItem(RBlocks.FIR_STAIRS);
  public static final Item PALM_STAIRS = registerBlockItem(RBlocks.PALM_STAIRS);
  public static final Item LAVENDER_TREE_STAIRS = registerBlockItem(RBlocks.LAVENDER_TREE_STAIRS);

  public static final Item DEAD_TRAPDOOR = registerBlockItem(RBlocks.DEAD_TRAPDOOR);
  public static final Item BURNED_TREE_TRAPDOOR = registerBlockItem(RBlocks.BURNED_TREE_TRAPDOOR);
  public static final Item MANGROVE_TRAPDOOR = registerBlockItem(RBlocks.MANGROVE_TRAPDOOR);
  // public static final Item BAMBOO_TRAPDOOR = registerBlockItem(RBlocks.BAMBOO_TRAPDOOR);
  public static final Item CEDAR_TRAPDOOR = registerBlockItem(RBlocks.CEDAR_TRAPDOOR);
  public static final Item CHERRY_TRAPDOOR = registerBlockItem(RBlocks.CHERRY_TRAPDOOR);
  public static final Item FIR_TRAPDOOR = registerBlockItem(RBlocks.FIR_TRAPDOOR);
  public static final Item PALM_TRAPDOOR = registerBlockItem(RBlocks.PALM_TRAPDOOR);
  public static final Item LAVENDER_TREE_TRAPDOOR = registerBlockItem(RBlocks.LAVENDER_TREE_TRAPDOOR);


  public static final Item COVERED_OAK_LOG = registerBlockItem(RBlocks.COVERED_OAK_LOG);
  public static final Item COVERED_SPRUCE_LOG = registerBlockItem(RBlocks.COVERED_SPRUCE_LOG);
  public static final Item COVERED_BIRCH_LOG = registerBlockItem(RBlocks.COVERED_BIRCH_LOG);
  public static final Item COVERED_JUNGLE_LOG = registerBlockItem(RBlocks.COVERED_JUNGLE_LOG);
  public static final Item COVERED_ACACIA_LOG = registerBlockItem(RBlocks.COVERED_ACACIA_LOG);
  public static final Item COVERED_DARK_OAK_LOG = registerBlockItem(RBlocks.COVERED_DARK_OAK_LOG);
  public static final Item COVERED_FIR_LOG = registerBlockItem(RBlocks.COVERED_FIR_LOG);
  public static final Item COVERED_PALM_LOG = registerBlockItem(RBlocks.COVERED_PALM_LOG);
  public static final Item COVERED_CHERRY_LOG = registerBlockItem(RBlocks.COVERED_CHERRY_LOG);
  public static final Item COVERED_CEDAR_LOG = registerBlockItem(RBlocks.COVERED_CEDAR_LOG);
  public static final Item COVERED_DEAD_LOG = registerBlockItem(RBlocks.COVERED_DEAD_LOG);


  public static final Item DEBUG_STICK = registerItem("debug_stick", () -> new DebugStickItem()).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
  public static final Item MOSS_COMPASS = registerItem("moss_compass", () -> new MossCompass()).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item GREEN_CACTUS_FRUIT = registerItem("green_cactus_fruit", () -> new GreenCactusFruit()).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item BLUE_CACTUS_FRUIT = registerItem("blue_cactus_fruit", () -> new BlueCactusFruit()).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item YELLOW_CACTUS_FRUIT = registerItem("yellow_cactus_fruit", () -> new ColoredCactusFruit(RBlocks.YELLOW_CACTUS, "Yellow")).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item RED_CACTUS_FRUIT = registerItem("red_cactus_fruit", () -> new ColoredCactusFruit(RBlocks.RED_CACTUS, "Red")).setCreativeTab(RCreativeTabs.DECORATIONS);

  public static final Item SALT = registerBlockItem(RBlocks.SALT);
  public static final Item SALT_ON_SAND = registerBlockItem(RBlocks.SALT_ON_SAND);
  public static final Item SALT_DUST = registerItem("salt_dust", () -> new Item());

  public static final Item COTTON_GRASS = registerBlockItem(RBlocks.COTTON_GRASS).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item HEATHER = registerBlockItem(RBlocks.HEATHER).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item FIREWEED = registerBlockItem(RBlocks.FIREWEED).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item PINK_ORCHID =  registerBlockItem(RBlocks.PINK_ORCHID).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item PASSION_FLOWER = registerBlockItem(RBlocks.PASSION_FLOWER).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item HELICONIA = registerBlockItem(RBlocks.HELICONIA).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item PINK_HEART = registerBlockItem(RBlocks.PINK_HEART).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item TORCH_GINGER = registerBlockItem(RBlocks.TORCH_GINGER).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item ORCHIDACEAE = registerBlockItem(RBlocks.ORCHIDACEAE).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item IPOMOEA = registerBlockItem(RBlocks.IPOMOEA).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item BROMELIADS = registerBlockItem(RBlocks.BROMELIADS).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item FICUS_ELASTICA = registerBlockItem(RBlocks.FICUS_ELASTICA).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item YELLOW_JUNGLE_ROSE = registerBlockItem(RBlocks.YELLOW_JUNGLE_ROSE).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item BIRD_OF_PARADISE = registerBlockItem(RBlocks.BIRD_OF_PARADISE).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item JUNGLE_BUSH = registerBlockItem(RBlocks.JUNGLE_BUSH).setCreativeTab(RCreativeTabs.DECORATIONS);



  // Other cactus fruits


  public static final Item PEAT_SOD = registerBlockItem(RBlocks.PEAT_SOD).setCreativeTab(RCreativeTabs.DECORATIONS);
  public static final Item PEAT = registerBlockItem(RBlocks.PEAT).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
  public static final Item MOSS_COVERED_PEAT = registerBlockItem(RBlocks.MOSS_COVERED_PEAT).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
  public static final Item GRASS_COVERED_PEAT = registerBlockItem(RBlocks.GRASS_COVERED_PEAT).setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
  public static final Item DRIED_PEAT = registerItem("dried_peat", Item::new).setCreativeTab(RCreativeTabs.DECORATIONS);

  private static Item registerBlockItem(Block block) {
    return registerBlockItem(block, new ItemBlock(block));
  }

  private static Item registerBlockItem(Block block, Item item) {
    // #v12-start
    ResourceLocation path = block.getRegistryName();
    if (path == null) {
      throw new IllegalArgumentException("block must have a registry name");
    }

    return registerItem(path.getResourcePath(), item);
    // #v12-end
    /* #fabric: return registerItem(net.minecraft.registry.Registries.BLOCK.getId(block).getPath(), item); */
  }

  private static Item registerItem(String name, Item item) {
    // #v12-start
    item.setRegistryName(new ResourceLocation(RGen.MOD_ID, name));
    item.setUnlocalizedName(name);
    // #v12-end
    /* #fabric: net.minecraft.registry.Registry.register(net.minecraft.registry.Registries.ITEM, net.minecraft.util.Identifier.of(RGen.MOD_ID, name), item); */
    items.add(item);
    return item;
  }

  // Items are created by the supplier, as newer versions need the name of an item to create it.
  private static Item registerItem(String name, java.util.function.Supplier<Item> item) {
    // #v12-start
    return registerItem(name, item.get());
    // #v12-end
    /* #fabric: return registerItem(name, net.macmv.rgen.compat.ItemSettings.build(name, item)); */
  }

  // Loads this class, which registers the items on fabric.
  public static void init() {}

  public static Set<Item> all() {
    return items;
  }

  // #v12-start
  public static void registerItems(IForgeRegistry<Item> reg) {
    for (Item i : items) {
      reg.register(i);
    }
  }

  public static void registerModels() {
    for (Item i : items) {
      if (i.getRegistryName().toString().equals("rgen:log")) {
        registerModel(i, LogType.FIR.meta, "rgen:fir_log");
        registerModel(i, LogType.PALM.meta, "rgen:palm_log");
        registerModel(i, LogType.CHERRY.meta, "rgen:cherry_log");
        registerModel(i, LogType.CEDAR.meta, "rgen:cedar_log");
      } else if (i.getRegistryName().toString().equals("rgen:log2")) {
        registerModel(i, LogType.MANGROVE.meta - 4, "rgen:mangrove_log");
        registerModel(i, LogType.LAVENDER_TREE.meta - 4, "rgen:lavender_tree_log");
        registerModel(i, LogType.BURNED_TREE.groupTwoMeta(), "rgen:burned_tree_log");
        registerModel(i, LogType.DEAD.meta - 4, "rgen:dead_log");
      } else if (i.getRegistryName().toString().equals("rgen:leaves")) {
        registerModel(i, LogType.FIR.meta, "rgen:fir_leaves");
        registerModel(i, LogType.PALM.meta, "rgen:palm_leaves");
        registerModel(i, LogType.CHERRY.meta, "rgen:cherry_leaves");
        registerModel(i, LogType.CEDAR.meta, "rgen:cedar_leaves");
      } else if (i.getRegistryName().toString().equals("rgen:leaves2")) {
        registerModel(i, LogType.MANGROVE.meta - 4, "rgen:mangrove_leaves");
        registerModel(i, LogType.LAVENDER_TREE.meta - 4, "rgen:lavender_tree_leaves");
        registerModel(i, LogType.BURNED_TREE.groupTwoMeta(), "rgen:burned_tree_leaves");
        registerModel(i, LogType.DEAD.meta - 4, "rgen:dead_leaves");
      } else if (i.getRegistryName().toString().equals("rgen:leaves3")) {
        registerModel(i, 0, "rgen:aspen_leaves");
        registerModel(i, 1, "rgen:red_seasonal_tree_leaves");
        registerModel(i, 2, "rgen:orange_seasonal_tree_leaves");
        registerModel(i, 3, "rgen:yellow_seasonal_tree_leaves");
      } else if (i.getRegistryName().toString().equals("rgen:sapling")) {
        registerModel(i, LogType.FIR.meta, "rgen:fir_sapling");
        registerModel(i, LogType.PALM.meta, "rgen:palm_sapling");
        registerModel(i, LogType.CHERRY.meta, "rgen:cherry_sapling");
        registerModel(i, LogType.CEDAR.meta, "rgen:cedar_sapling");
        registerModel(i, LogType.MANGROVE.meta, "rgen:mangrove_sapling");
        registerModel(i, LogType.LAVENDER_TREE.meta, "rgen:lavender_tree_sapling");
        registerModel(i, LogType.SEASONAL.meta, "rgen:seasonal_sapling");
        registerModel(i, LogType.DEAD.meta, "rgen:dead_sapling");
      } else if (i.getRegistryName().toString().equals("rgen:burned_tree_sapling")) {
        registerModel(i, 0, "rgen:burned_tree_sapling");
      } else if (i.getRegistryName().toString().equals("rgen:sapling2")) {
        registerModel(i, LogType.ASPEN.meta - 8, "rgen:aspen_sapling");
        registerModel(i, LogType.RED_SEASONAL_TREE.meta - 8, "rgen:red_seasonal_tree_sapling");
        registerModel(i, LogType.ORANGE_SEASONAL_TREE.meta - 8, "rgen:orange_seasonal_tree_sapling");
        registerModel(i, LogType.YELLOW_SEASONAL_TREE.meta - 8, "rgen:yellow_seasonal_tree_sapling");
      } else if (i.getRegistryName().toString().equals("rgen:planks")) {
        registerModel(i, LogType.FIR.meta, "rgen:fir_planks");
        registerModel(i, LogType.PALM.meta, "rgen:palm_planks");
        registerModel(i, LogType.CHERRY.meta, "rgen:cherry_planks");
        registerModel(i, LogType.CEDAR.meta, "rgen:cedar_planks");
        registerModel(i, LogType.MANGROVE.meta, "rgen:mangrove_planks");
        registerModel(i, LogType.LAVENDER_TREE.meta, "rgen:lavender_tree_planks");
        registerModel(i, LogType.DEAD.meta, "rgen:dead_planks");
        registerModel(i, LogType.BURNED_TREE.meta, "rgen:burned_tree_planks");
      } else if (i.getRegistryName().toString().equals("rgen:plank_slab")) {
        registerModel(i, LogType.FIR.meta, "rgen:fir_plank_slab");
        registerModel(i, LogType.PALM.meta, "rgen:palm_plank_slab");
        registerModel(i, LogType.CHERRY.meta, "rgen:cherry_plank_slab");
        registerModel(i, LogType.CEDAR.meta, "rgen:cedar_plank_slab");
        registerModel(i, LogType.MANGROVE.meta, "rgen:mangrove_plank_slab");
        registerModel(i, LogType.LAVENDER_TREE.meta, "rgen:lavender_tree_plank_slab");
        registerModel(i, 6, "rgen:dead_plank_slab");
        registerModel(i, 7, "rgen:burned_tree_plank_slab");
      } else if (i.getRegistryName().toString().equals("rgen:flower")) {
        registerModel(i, FlowerBlock.FlowerType.FORGETMENOT.meta, "rgen:forgetmenot");
      } else if (i.getRegistryName().toString().equals("rgen:green_pumpkin")) {
        registerModel(i, 0, "rgen:green_pumpkin");
        registerModel(i, 1, "rgen:carved_green_pumpkin");
      } else if (i.getRegistryName().toString().equals("rgen:mossy_stump")) {
        registerModel(i, 0, "rgen:mossy_oak_stump");
        registerModel(i, 1, "rgen:mossy_birch_stump");
      } else if (i == HANGING_VINES) {
        for (HangingVines.Flower flower : HangingVines.Flower.values()) {
          String model = flower == HangingVines.Flower.NONE ? "hanging_vines" : flower.getName() + "_hanging_vines";
          registerModel(i, flower.itemMeta(), "rgen:" + model);
        }
      } else if (i == SCORCHED_DIRT) {
        registerModel(i, 0, "rgen:scorched_dirt");
        registerModel(i, 1, "rgen:scorched_dirt");
      } else if (i.getRegistryName().toString().equals("rgen:loose_rock")) {
        registerModel(i, 0, "rgen:small_rock");
        registerModel(i, 1, "rgen:medium_rock");
        registerModel(i, 2, "rgen:large_rock");
      } else if (i.getRegistryName().toString().equals("rgen:dried_grass")) {
        registerModel(i, 0, "rgen:dried_grass");
      } else if (i.getRegistryName().toString().equals("rgen:golden_grass")) {
        registerModel(i, 0, "rgen:golden_grass");
      } else if (i.getRegistryName().toString().equals("rgen:dune_grass")) {
        registerModel(i, 0, "rgen:dune_grass");
      } else {
        ModelResourceLocation location = new ModelResourceLocation(i.getRegistryName(), "inventory");
        ModelLoader.setCustomModelResourceLocation(i, 0, location);
      }
    }
  }

  private static void registerModel(Item item, int meta, String name) {
    ModelResourceLocation location = new ModelResourceLocation(name, "inventory");
    ModelLoader.setCustomModelResourceLocation(item, meta, location);
  }
  // #v12-end
}
