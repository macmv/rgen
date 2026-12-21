package net.macmv.rgen;

import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.block.state.IBlockState;
import net.minecraft.client.renderer.block.model.ModelResourceLocation;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.init.Blocks;
import net.minecraft.item.Item;
import net.minecraft.item.ItemBlock;
import net.minecraft.item.ItemStack;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.MathHelper;
import net.minecraft.world.World;
import net.minecraftforge.client.model.ModelLoader;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;
import net.minecraftforge.registries.IForgeRegistry;

public final class ElephantGrassContent {
  public static final ElephantGrassBlock BLOCK = new ElephantGrassBlock();
  public static final Item ITEM = new GrassItem().setRegistryName(BLOCK.getRegistryName())
      .setCreativeTab(RCreativeTabs.DECORATIONS);

  private ElephantGrassContent() {}

  public static void registerBlocks(IForgeRegistry<Block> registry) { registry.register(BLOCK); }
  public static void registerItems(IForgeRegistry<Item> registry) { registry.register(ITEM); }

  @SideOnly(Side.CLIENT)
  public static void registerModels() {
    ModelLoader.setCustomModelResourceLocation(ITEM, 0, new ModelResourceLocation(BLOCK.getRegistryName(), "inventory"));
  }

  private static final class GrassItem extends ItemBlock {
    private GrassItem() { super(BLOCK); }

    @Override public boolean placeBlockAt(ItemStack stack, EntityPlayer player, World world, BlockPos pos,
        EnumFacing side, float hitX, float hitY, float hitZ, IBlockState state) {
      if (!BLOCK.canPlaceBlockAt(world, pos)) return false;
      if (player != null && (!player.canPlayerEdit(pos.up(), side, stack)
          || !player.canPlayerEdit(pos.up(2), side, stack))) return false;

      IBlockState previous = world.getBlockState(pos);
      boolean variantB = ((MathHelper.getPositionRandom(pos) >>> 16) & 1) != 0;
      IBlockState base = state.withProperty(ElephantGrassBlock.SECTION, 0)
          .withProperty(ElephantGrassBlock.VARIANT_B, variantB);
      if (!world.setBlockState(pos, base, 2)) return false;
      for (int section = 1; section < 3; section++) {
        if (!world.setBlockState(pos.up(section), base.withProperty(ElephantGrassBlock.SECTION, section), 2)) {
          world.setBlockState(pos, previous, 2);
          for (int placed = 1; placed < section; placed++) {
            world.setBlockState(pos.up(placed), Blocks.AIR.getDefaultState(), 2);
          }
          return false;
        }
      }
      if (!world.isRemote) {
        for (int section = 0; section < 3; section++) {
          world.notifyNeighborsOfStateChange(pos.up(section), BLOCK, false);
        }
      }
      return true;
    }
  }
}
