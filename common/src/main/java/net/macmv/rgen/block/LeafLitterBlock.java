package net.macmv.rgen.block;

import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.PropertyDirection;
import net.minecraft.block.properties.PropertyInteger;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.util.BlockRenderLayer;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.NonNullList;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;

import java.util.Random;

/** Four directions times four amounts use all sixteen 1.12 block states. */
public class LeafLitterBlock extends Block {
  public static final PropertyDirection FACING = PropertyDirection.create("facing", EnumFacing.Plane.HORIZONTAL);
  public static final PropertyInteger AMOUNT = PropertyInteger.create("amount", 1, 4);
  private final AxisAlignedBB outline;

  public LeafLitterBlock() {
    this(1);
  }

  public LeafLitterBlock(int outlinePixels) {
    super(Material.PLANTS);
    outline = new AxisAlignedBB(0, 0, 0, 1, outlinePixels / 16.0, 1);
    setDefaultState(blockState.getBaseState().withProperty(FACING, EnumFacing.NORTH).withProperty(AMOUNT, 1));
    setHardness(0.1F);
    setSoundType(SoundType.PLANT);
    setCreativeTab(RCreativeTabs.DECORATIONS);
  }

  @Override public boolean isOpaqueCube(IBlockState state) { return false; }
  @Override public boolean isFullCube(IBlockState state) { return false; }
  @Override public boolean isPassable(IBlockAccess world, BlockPos pos) { return true; }
  @Override public boolean isReplaceable(IBlockAccess world, BlockPos pos) { return true; }
  @Override public AxisAlignedBB getCollisionBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) { return NULL_AABB; }
  @Override public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) { return outline; }
  @Override public BlockRenderLayer getBlockLayer() { return BlockRenderLayer.CUTOUT; }

  @Override
  public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return world.getBlockState(pos.down()).isSideSolid(world, pos.down(), EnumFacing.UP);
  }

  @Override
  public void neighborChanged(IBlockState state, World world, BlockPos pos, Block neighbor, BlockPos fromPos) {
    if (!canPlaceBlockAt(world, pos)) {
      dropBlockAsItem(world, pos, state, 0);
      world.setBlockToAir(pos);
    }
  }

  @Override
  public IBlockState getStateForPlacement(World world, BlockPos pos, EnumFacing side,
      float hitX, float hitY, float hitZ, int meta, EntityLivingBase placer) {
    return getDefaultState().withProperty(FACING, placer.getHorizontalFacing().getOpposite());
  }

  @Override
  public void getDrops(NonNullList<ItemStack> drops, IBlockAccess world, BlockPos pos,
      IBlockState state, int fortune) {
    drops.add(new ItemStack(Item.getItemFromBlock(this), state.getValue(AMOUNT)));
  }

  @Override public int quantityDropped(Random random) { return 1; }

  @Override
  public IBlockState getStateFromMeta(int meta) {
    return getDefaultState().withProperty(FACING, EnumFacing.getHorizontal(meta & 3))
        .withProperty(AMOUNT, (meta >> 2) + 1);
  }

  @Override
  public int getMetaFromState(IBlockState state) {
    return state.getValue(FACING).getHorizontalIndex() | ((state.getValue(AMOUNT) - 1) << 2);
  }

  @Override protected BlockStateContainer createBlockState() { return new BlockStateContainer(this, FACING, AMOUNT); }
}
