package net.macmv.rgen.block;


import java.util.Random;
import net.minecraft.block.Block;
import net.minecraft.block.IGrowable;
import net.minecraft.creativetab.CreativeTabs;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.ItemStack;
import net.minecraft.block.properties.PropertyEnum;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.util.BlockRenderLayer;
import net.minecraft.util.IStringSerializable;
import net.minecraft.util.NonNullList;
import net.minecraft.util.math.RayTraceResult;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;

public class HangingVines extends Block implements IGrowable {
  private static final AxisAlignedBB BODY_BOX = new AxisAlignedBB(2 / 16.0, 0, 2 / 16.0, 14 / 16.0, 1, 14 / 16.0);
  private static final AxisAlignedBB TIP_BOX = new AxisAlignedBB(2 / 16.0, 0.5, 2 / 16.0, 14 / 16.0, 1, 14 / 16.0);

  public static final PropertyEnum<Flower> FLOWER = PropertyEnum.create("flower", Flower.class);
  public static final PropertyEnum<Type> TYPE = PropertyEnum.create("type", Type.class);

  public HangingVines(BlockSettings settings) {
    super(settings.material);
    this.setDefaultState(this.blockState.getBaseState().withProperty(TYPE, Type.BOTTOM).withProperty(FLOWER, Flower.NONE));
  }

  // LOOK
  @Override
  public boolean isOpaqueCube(IBlockState state) {
    return false;
  }
  @Override
  public boolean isFullCube(IBlockState state) {
    return false;
  }
  @SideOnly(Side.CLIENT)
  @Override
  public BlockRenderLayer getBlockLayer() {
    return BlockRenderLayer.CUTOUT_MIPPED;
  }


  @Override
  public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) {
    return getActualState(state, world, pos).getValue(TYPE) == Type.STANDARD ? BODY_BOX : TIP_BOX;
  }

  // CAN WALK THROUGH
  @Override
  public AxisAlignedBB getCollisionBoundingBox(IBlockState state, IBlockAccess worldIn, BlockPos pos) {
    return NULL_AABB; // No collision box
  }

  @Override
  public boolean isPassable(IBlockAccess worldIn, BlockPos pos) {
    return true; // Makes the block passable
  }

  @Override
  public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return world.isAirBlock(pos) && super.canPlaceBlockAt(world, pos) && hasSupport(world, pos);
  }

  @Override
  public void neighborChanged(IBlockState state, World world, BlockPos pos, Block neighbor, BlockPos fromPos) {
    super.neighborChanged(state, world, pos, neighbor, fromPos);
    if (!world.isRemote && !hasSupport(world, pos)) {
      world.destroyBlock(pos, true);
    }
  }

  private boolean hasSupport(IBlockAccess world, BlockPos pos) {
    BlockPos abovePos = pos.up();
    IBlockState aboveState = world.getBlockState(abovePos);
    Block above = aboveState.getBlock();
    return above == this || above.isLeaves(aboveState, world, abovePos) || above.isWood(world, abovePos);
  }

  @Override
  public boolean canGrow(World world, BlockPos pos, IBlockState state, boolean isClient) {
    return pos.getY() > 0 && hasSupport(world, pos) && world.isAirBlock(pos.down());
  }

  @Override
  public boolean canUseBonemeal(World world, Random random, BlockPos pos, IBlockState state) {
    return canGrow(world, pos, state, false);
  }

  @Override
  public void grow(World world, Random random, BlockPos pos, IBlockState state) {
    if (canGrow(world, pos, state, false)) {
      world.setBlockState(pos.down(), state.withProperty(TYPE, Type.BOTTOM), 3);
    }
  }

  @Override
  public void getSubBlocks(CreativeTabs tab, NonNullList<ItemStack> items) {
    for (Flower flower : Flower.values()) {
      items.add(new ItemStack(this, 1, flower.itemMeta()));
    }
  }

  @Override
  public int damageDropped(IBlockState state) {
    return state.getValue(FLOWER).itemMeta();
  }

  @Override
  public ItemStack getPickBlock(IBlockState state, RayTraceResult target, World world, BlockPos pos, EntityPlayer player) {
    return new ItemStack(this, 1, damageDropped(state));
  }

  // SETS THE STATE WORK
  @Override
  protected BlockStateContainer createBlockState() {
    return new BlockStateContainer(this, TYPE, FLOWER);
  }
  @Override
  public IBlockState getActualState(IBlockState state, IBlockAccess world, BlockPos pos) {
    IBlockState belowState = world.getBlockState(pos.down());
    if (belowState.getBlock() == this) {
      return state.withProperty(TYPE, Type.STANDARD);
    } else {
      return state.withProperty(TYPE, Type.BOTTOM);
    }
  }
  @Override
  public int getMetaFromState(IBlockState state) {
    return state.getValue(FLOWER).itemMeta() | (state.getValue(TYPE) == Type.STANDARD ? 1 : 0);
  }
  @Override
  public IBlockState getStateFromMeta(int meta) {
    return getDefaultState()
        .withProperty(TYPE, (meta & 1) == 1 ? Type.STANDARD : Type.BOTTOM)
        .withProperty(FLOWER, Flower.fromMeta(meta));
  }
  public enum Flower implements IStringSerializable {
    NONE("none"), WHITE("white"), PINK("pink"), RED("red"), ORANGE("orange");

    private static final Flower[] VALUES = values();
    private final String name;

    Flower(String name) { this.name = name; }

    @Override
    public String getName() { return name; }

    public int itemMeta() { return ordinal() << 1; }

    public static Flower fromMeta(int meta) {
      int index = meta >>> 1;
      return index < VALUES.length ? VALUES[index] : NONE;
    }
  }

  public enum Type implements IStringSerializable {
    BOTTOM("bottom"),
    STANDARD("standard");

    private final String name;

    Type(String name) {
      this.name = name;
    }

    @Override
    public String getName() {
      return this.name;
    }
  }

}
