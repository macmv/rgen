package net.macmv.rgen;

import net.minecraft.block.Block;
import net.minecraft.block.BlockBush;
import net.minecraft.block.SoundType;
import net.minecraft.block.properties.PropertyBool;
import net.minecraft.block.properties.PropertyInteger;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.init.Blocks;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;

public final class ElephantGrassBlock extends BlockBush {
  static final PropertyInteger SECTION = PropertyInteger.create("section", 0, 2);
  static final PropertyBool VARIANT_B = PropertyBool.create("variant_b");
  private static final AxisAlignedBB BOUNDS = new AxisAlignedBB(0.1, 0, 0.1, 0.9, 1, 0.9);

  public ElephantGrassBlock() {
    setRegistryName("rgen", "elephant_grass");
    setUnlocalizedName("rgen.elephant_grass");
    setSoundType(SoundType.PLANT);
    setTickRandomly(false);
    setDefaultState(blockState.getBaseState().withProperty(SECTION, 0).withProperty(VARIANT_B, false));
  }

  @Override protected BlockStateContainer createBlockState() {
    return new BlockStateContainer(this, SECTION, VARIANT_B);
  }

  @Override public int getMetaFromState(IBlockState state) {
    return state.getValue(SECTION) | (state.getValue(VARIANT_B) ? 4 : 0);
  }

  @Override public IBlockState getStateFromMeta(int meta) {
    return getDefaultState().withProperty(SECTION, Math.min(meta & 3, 2)).withProperty(VARIANT_B, (meta & 4) != 0);
  }

  @Override public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) {
    return BOUNDS;
  }

  @Override public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return pos.getY() > 0 && pos.getY() + 2 < world.getHeight()
        && super.canPlaceBlockAt(world, pos) && world.isAirBlock(pos.up()) && world.isAirBlock(pos.up(2));
  }

  @Override public boolean canBlockStay(World world, BlockPos pos, IBlockState state) {
    BlockPos base = pos.down(state.getValue(SECTION));
    IBlockState soil = world.getBlockState(base.down());
    if (!canSustainBush(soil)) return false;
    for (int section = 0; section < 3; section++) {
      if (world.getBlockState(base.up(section)) != state.withProperty(SECTION, section)) return false;
    }
    return true;
  }

  @Override public void neighborChanged(IBlockState state, World world, BlockPos pos, Block neighbor, BlockPos fromPos) {
    if (!world.isRemote && world.getBlockState(pos) == state) {
      super.neighborChanged(state, world, pos, neighbor, fromPos);
    }
  }

  @Override public void breakBlock(World world, BlockPos pos, IBlockState state) {
    BlockPos base = pos.down(state.getValue(SECTION));
    for (int section = 0; section < 3; section++) {
      BlockPos other = base.up(section);
      if (!other.equals(pos) && world.getBlockState(other) == state.withProperty(SECTION, section)) {
        world.setBlockState(other, Blocks.AIR.getDefaultState(), 2);
      }
    }
    super.breakBlock(world, pos, state);
  }
}
