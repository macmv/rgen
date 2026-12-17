package net.macmv.rgen.block;

import net.minecraft.block.Block;
import net.minecraft.block.BlockBush;
import net.minecraft.block.IGrowable;
import net.minecraft.block.properties.PropertyBool;
import net.minecraft.block.properties.PropertyInteger;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.Entity;
import net.minecraft.entity.item.EntityItem;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.util.DamageSource;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.EnumHand;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.RayTraceResult;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;

import java.util.Random;

/** Sweet berry growth and harvest behavior, with an optional two-block mature form. */
public class BerryBushBlock extends BlockBush implements IGrowable {
  public static final PropertyInteger AGE = PropertyInteger.create("age", 0, 3);
  public static final PropertyBool UPPER = PropertyBool.create("upper");
  private final boolean tall;
  private final boolean prickly;
  private Item berries;

  public BerryBushBlock(boolean tall, boolean prickly) {
    this.tall = tall;
    this.prickly = prickly;
    setCreativeTab(null);
    setDefaultState(blockState.getBaseState().withProperty(AGE, 0).withProperty(UPPER, false));
    setTickRandomly(true);
    setLightOpacity(0);
  }

  public BerryBushBlock berries(Item berries) {
    this.berries = berries;
    return this;
  }

  @Override
  public ItemStack getPickBlock(IBlockState state, RayTraceResult target, World world,
      BlockPos pos, EntityPlayer player) {
    return new ItemStack(berries);
  }

  @Override
  public void updateTick(World world, BlockPos pos, IBlockState state, Random random) {
    if (world.isRemote || state.getValue(UPPER) || !world.isAreaLoaded(pos, 1)) return;
    if (tall && state.getValue(AGE) >= 1 && world.getBlockState(pos.up()).getBlock() != this) {
      if (world.isAirBlock(pos.up()))
        world.setBlockState(pos.up(), getDefaultState().withProperty(AGE, state.getValue(AGE)).withProperty(UPPER, true), 3);
      else
        world.setBlockState(pos, state.withProperty(AGE, 0), 3);
      return;
    }
    if (state.getValue(AGE) < 3 && world.getLightFromNeighbors(pos.up()) >= 9 && random.nextInt(5) == 0)
      advance(world, pos, state);
  }

  private void advance(World world, BlockPos pos, IBlockState state) {
    int nextAge = state.getValue(AGE) + 1;
    if (tall && nextAge == 1 && !world.isAirBlock(pos.up())) return;
    world.setBlockState(pos, state.withProperty(AGE, nextAge), 3);
    if (tall && nextAge >= 1)
      world.setBlockState(pos.up(), getDefaultState().withProperty(AGE, nextAge).withProperty(UPPER, true), 3);
  }

  @Override public boolean canGrow(World world, BlockPos pos, IBlockState state, boolean client) {
    if (state.getValue(UPPER)) return false;
    return state.getValue(AGE) < 3 && (!tall || state.getValue(AGE) != 0 || world.isAirBlock(pos.up()));
  }
  @Override public boolean canUseBonemeal(World world, Random random, BlockPos pos, IBlockState state) {
    return random.nextFloat() < 0.45F;
  }
  @Override public void grow(World world, Random random, BlockPos pos, IBlockState state) {
    if (canGrow(world, pos, state, false)) advance(world, pos, state);
  }

  @Override
  public boolean onBlockActivated(World world, BlockPos pos, IBlockState state, EntityPlayer player,
      EnumHand hand, EnumFacing side, float hitX, float hitY, float hitZ) {
    if (state.getValue(AGE) < 2) return false;
    if (!world.isRemote) {
      BlockPos base = state.getValue(UPPER) ? pos.down() : pos;
      int count = 1 + world.rand.nextInt(2) + (state.getValue(AGE) == 3 ? 1 : 0);
      spawnAsEntity(world, base, new ItemStack(berries, count));
      world.setBlockState(base, getDefaultState().withProperty(AGE, 1), 3);
      if (tall) world.setBlockState(base.up(), getDefaultState().withProperty(AGE, 1).withProperty(UPPER, true), 3);
    }
    return true;
  }

  @Override
  public void onEntityCollidedWithBlock(World world, BlockPos pos, IBlockState state, Entity entity) {
    if (!prickly || state.getValue(AGE) == 0 || entity instanceof EntityItem) return;
    entity.motionX *= 0.8D;
    entity.motionZ *= 0.8D;
    if (!world.isRemote && (Math.abs(entity.motionX) > 0.003D || Math.abs(entity.motionZ) > 0.003D))
      entity.attackEntityFrom(DamageSource.CACTUS, 1.0F);
  }

  @Override public void onFallenUpon(World world, BlockPos pos, Entity entity, float distance) {
    // Vanilla berry bushes absorb fall damage.
  }

  @Override
  public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) {
    int age = state.getValue(AGE);
    if (tall) {
      // The elderberry cross textures fill the lower block, while the upper
      // texture only occupies its bottom nine pixels.
      double inset = state.getValue(UPPER) || age == 0 ? 2D / 16D : 1D / 16D;
      double height = state.getValue(UPPER) ? 9D / 16D : 1D;
      return new AxisAlignedBB(inset, 0, inset, 1 - inset, height, 1 - inset);
    }
    double inset = age == 0 ? 5D / 16D : age == 1 ? 3D / 16D : 1D / 16D;
    double height = state.getValue(UPPER) ? 1D : age == 0 ? 6D / 16D : age == 1 ? 10D / 16D : 1D;
    return new AxisAlignedBB(inset, 0, inset, 1 - inset, height, 1 - inset);
  }

  @Override
  public void neighborChanged(IBlockState state, World world, BlockPos pos, Block neighbor, BlockPos fromPos) {
    if (state.getValue(UPPER)) {
      IBlockState below = world.getBlockState(pos.down());
      if (below.getBlock() != this || below.getValue(UPPER) || below.getValue(AGE) < 1)
        world.setBlockToAir(pos);
    } else if (!canBlockStay(world, pos, state)) {
      dropBlockAsItem(world, pos, state, 0);
      world.setBlockToAir(pos);
    } else if (tall && state.getValue(AGE) >= 1 && world.getBlockState(pos.up()).getBlock() != this) {
      if (world.isAirBlock(pos.up()))
        world.setBlockState(pos.up(), getDefaultState().withProperty(AGE, state.getValue(AGE)).withProperty(UPPER, true), 3);
      else
        world.setBlockState(pos, state.withProperty(AGE, 0), 3);
    }
  }

  @Override
  public void breakBlock(World world, BlockPos pos, IBlockState state) {
    if (tall) {
      BlockPos other = state.getValue(UPPER) ? pos.down() : pos.up();
      IBlockState otherState = world.getBlockState(other);
      if (otherState.getBlock() == this
          && (!state.getValue(UPPER) || otherState.getValue(AGE) >= 1))
        world.setBlockToAir(other);
    }
    super.breakBlock(world, pos, state);
  }

  @Override
  public void getDrops(net.minecraft.util.NonNullList<ItemStack> drops, IBlockAccess world,
      BlockPos pos, IBlockState state, int fortune) {
    if (berries == null) return;
    int age = state.getValue(AGE);
    int count = age >= 2 ? 1 + RANDOM.nextInt(2) + (age == 3 ? 1 : 0) : 1;
    drops.add(new ItemStack(berries, count));
  }

  @Override public IBlockState getStateFromMeta(int meta) {
    return getDefaultState().withProperty(AGE, meta & 3).withProperty(UPPER, (meta & 4) != 0);
  }
  @Override public int getMetaFromState(IBlockState state) {
    return state.getValue(AGE) | (state.getValue(UPPER) ? 4 : 0);
  }
  @Override protected BlockStateContainer createBlockState() { return new BlockStateContainer(this, AGE, UPPER); }
}
