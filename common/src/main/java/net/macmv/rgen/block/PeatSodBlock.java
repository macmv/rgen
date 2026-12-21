package net.macmv.rgen.block;

import net.macmv.rgen.item.RItems;
import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.PropertyDirection;
import net.minecraft.block.properties.PropertyInteger;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.Entity;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.EnumHand;
import net.minecraft.util.Mirror;
import net.minecraft.util.Rotation;
import net.minecraft.util.SoundCategory;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;

import javax.annotation.Nullable;
import java.util.List;
import java.util.Random;

public class PeatSodBlock extends Block {
  public static final PropertyDirection FACING = PropertyDirection.create("facing", EnumFacing.Plane.HORIZONTAL);
  public static final PropertyInteger AMOUNT = PropertyInteger.create("amount", 1, 3);
  private static final AxisAlignedBB[] SODS = {
      new AxisAlignedBB(0, 0, .5, 1, .5, 1),
      new AxisAlignedBB(0, 0, 0, 1, .5, .5),
      new AxisAlignedBB(0, .5, 0, .5, 1, 1),
      new AxisAlignedBB(.5, .5, 0, 1, 1, 1)
  };

  public PeatSodBlock() {
    super(Material.GROUND);
    setDefaultState(blockState.getBaseState().withProperty(FACING, EnumFacing.NORTH).withProperty(AMOUNT, 1));
    setHardness(0.6F);
    setSoundType(SoundType.GROUND);
    setHarvestLevel("shovel", 0);
  }

  @Override public boolean isOpaqueCube(IBlockState state) { return false; }
  @Override public boolean isFullCube(IBlockState state) { return false; }

  @Override
  public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return super.canPlaceBlockAt(world, pos) && supported(world, pos);
  }

  private boolean supported(World world, BlockPos pos) {
    return world.getBlockState(pos.down()).isSideSolid(world, pos.down(), EnumFacing.UP);
  }

  @Override
  public void neighborChanged(IBlockState state, World world, BlockPos pos, Block block, BlockPos fromPos) {
    if (!world.isRemote && !supported(world, pos)) {
      dropBlockAsItem(world, pos, state, 0);
      world.setBlockToAir(pos);
    }
  }

  @Override
  public boolean onBlockActivated(World world, BlockPos pos, IBlockState state, EntityPlayer player,
      EnumHand hand, EnumFacing face, float hitX, float hitY, float hitZ) {
    ItemStack held = player.getHeldItem(hand);
    if (held.getItem() != RItems.PEAT_SOD || !player.canPlayerEdit(pos, face, held)) return false;
    int amount = state.getValue(AMOUNT);
    AxisAlignedBB added = orient(SODS[amount], state.getValue(FACING)).offset(pos);
    if (!world.checkNoEntityCollision(added)) return false;
    if (world.isRemote) return true;

    IBlockState next = amount == 3 ? RBlocks.PEAT.getDefaultState() : state.withProperty(AMOUNT, amount + 1);
    if (!world.setBlockState(pos, next, 3)) return false;
    SoundType sound = next.getBlock().getSoundType(next, world, pos, player);
    world.playSound(null, pos, sound.getPlaceSound(), SoundCategory.BLOCKS,
        (sound.getVolume() + 1) / 2, sound.getPitch() * 0.8F);
    if (!player.capabilities.isCreativeMode) held.shrink(1);
    return true;
  }

  @Override public Item getItemDropped(IBlockState state, Random random, int fortune) { return RItems.PEAT_SOD; }
  @Override public int quantityDropped(IBlockState state, int fortune, Random random) { return state.getValue(AMOUNT); }

  @Override
  public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess world, BlockPos pos) {
    AxisAlignedBB bounds = orient(SODS[0], state.getValue(FACING));
    for (int i = 1; i < state.getValue(AMOUNT); i++) bounds = bounds.union(orient(SODS[i], state.getValue(FACING)));
    return bounds;
  }

  @Override
  public void addCollisionBoxToList(IBlockState state, World world, BlockPos pos, AxisAlignedBB entityBox,
      List<AxisAlignedBB> boxes, @Nullable Entity entity, boolean actualState) {
    for (int i = 0; i < state.getValue(AMOUNT); i++) {
      addCollisionBoxToList(pos, entityBox, boxes, orient(SODS[i], state.getValue(FACING)));
    }
  }

  private static AxisAlignedBB orient(AxisAlignedBB box, EnumFacing facing) {
    switch (facing) {
      case EAST: return new AxisAlignedBB(1 - box.maxZ, box.minY, box.minX, 1 - box.minZ, box.maxY, box.maxX);
      case SOUTH: return new AxisAlignedBB(1 - box.maxX, box.minY, 1 - box.maxZ, 1 - box.minX, box.maxY, 1 - box.minZ);
      case WEST: return new AxisAlignedBB(box.minZ, box.minY, 1 - box.maxX, box.maxZ, box.maxY, 1 - box.minX);
      default: return box;
    }
  }

  @Override
  public IBlockState getStateForPlacement(World world, BlockPos pos, EnumFacing side,
      float hitX, float hitY, float hitZ, int meta, EntityLivingBase placer) {
    return getDefaultState().withProperty(FACING, placer.getHorizontalFacing().getOpposite());
  }

  @Override public IBlockState withRotation(IBlockState state, Rotation rotation) {
    return state.withProperty(FACING, rotation.rotate(state.getValue(FACING)));
  }

  @Override public IBlockState withMirror(IBlockState state, Mirror mirror) {
    return state.withRotation(mirror.toRotation(state.getValue(FACING)));
  }

  @Override public IBlockState getStateFromMeta(int meta) {
    return getDefaultState().withProperty(FACING, EnumFacing.getHorizontal(meta & 3))
        .withProperty(AMOUNT, Math.min(3, (meta >> 2) + 1));
  }

  @Override public int getMetaFromState(IBlockState state) {
    return state.getValue(FACING).getHorizontalIndex() | ((state.getValue(AMOUNT) - 1) << 2);
  }

  @Override protected BlockStateContainer createBlockState() {
    return new BlockStateContainer(this, FACING, AMOUNT);
  }
}
