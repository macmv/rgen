package net.macmv.rgen.block;

import net.macmv.rgen.MathUtil;
import net.minecraft.block.Block;
import net.minecraft.block.properties.PropertyBool;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.util.BlockRenderLayer;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;

public class Bamboo extends Block {
  public static final PropertyBool HAS_LEAVES = PropertyBool.create("has_leaves");
  public static final PropertyBool LARGE_LEAVES = PropertyBool.create("large_leaves");

  private static final AxisAlignedBB PLAIN_OUTLINE = MathUtil.aabb(5, 0, 5, 11, 16, 11);
  private static final AxisAlignedBB LEAFY_OUTLINE = MathUtil.aabb(3, 0, 3, 13, 16, 13);
  private static final AxisAlignedBB COLLISION = MathUtil.aabb(6.5, 0, 6.5, 9.5, 16, 9.5);

  public Bamboo(BlockSettings settings) {
    super(settings.material);
    setDefaultState(blockState.getBaseState().withProperty(HAS_LEAVES, false).withProperty(LARGE_LEAVES, false));
  }

  @Override
  public EnumOffsetType getOffsetType() {
    return EnumOffsetType.XZ;
  }

  @Override
  public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos /* #fabric:, net.minecraft.block.ShapeContext context */) {
    AxisAlignedBB outline = state.getValue(LARGE_LEAVES) ? LEAFY_OUTLINE : PLAIN_OUTLINE;
    return outline.offset(state.getOffset(world, pos));
  }

  @Override
  public AxisAlignedBB getCollisionBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) {
    return COLLISION.offset(state.getOffset(world, pos));
  }

  @Override
  public boolean isOpaqueCube(IBlockState state) {
    return false;
  }

  @Override
  public boolean isFullCube(IBlockState state) {
    return false;
  }

  @Override
  @SideOnly(Side.CLIENT)
  public BlockRenderLayer getBlockLayer() {
    return BlockRenderLayer.CUTOUT;
  }

  @Override
  public IBlockState getStateFromMeta(int meta) {
    // Older worlds stored the quadrant in the low bits. The leaf bit is unchanged.
    return getDefaultState().withProperty(HAS_LEAVES, (meta & 4) != 0).withProperty(LARGE_LEAVES, (meta & 8) != 0);
  }

  @Override
  public int getMetaFromState(IBlockState state) {
    return (state.getValue(HAS_LEAVES) ? 4 : 0) | (state.getValue(LARGE_LEAVES) ? 8 : 0);
  }

  @Override
  protected BlockStateContainer createBlockState() {
    return new BlockStateContainer(this, HAS_LEAVES, LARGE_LEAVES);
  }
}
