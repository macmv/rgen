package net.macmv.rgen.item;

import net.macmv.rgen.block.LeafLitterBlock;
import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.ItemBlock;
import net.minecraft.item.ItemStack;
import net.minecraft.util.EnumActionResult;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.EnumHand;
import net.minecraft.util.SoundCategory;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;

public class LeafLitterItem extends ItemBlock {
  public LeafLitterItem(Block block) { super(block); }

  @Override
  public EnumActionResult onItemUse(EntityPlayer player, World world, BlockPos pos, EnumHand hand,
      EnumFacing face, float hitX, float hitY, float hitZ) {
    IBlockState state = world.getBlockState(pos);
    if (state.getBlock() == block && state.getValue(LeafLitterBlock.AMOUNT) == 4) {
      BlockPos adjacent = pos.offset(face);
      IBlockState adjacentState = world.getBlockState(adjacent);
      if (adjacentState.getBlock() == block) {
        return adjacentState.getValue(LeafLitterBlock.AMOUNT) == 4
            ? EnumActionResult.FAIL : onItemUse(player, world, adjacent, hand, face, hitX, hitY, hitZ);
      }
      if (!adjacentState.getBlock().isReplaceable(world, adjacent)) return EnumActionResult.FAIL;
      return super.onItemUse(player, world, adjacent, hand, face, hitX, hitY, hitZ);
    }
    if (state.getBlock() == block && state.getValue(LeafLitterBlock.AMOUNT) < 4) {
      ItemStack stack = player.getHeldItem(hand);
      if (!player.canPlayerEdit(pos, face, stack)) return EnumActionResult.FAIL;
      IBlockState next = state.withProperty(LeafLitterBlock.AMOUNT, state.getValue(LeafLitterBlock.AMOUNT) + 1);
      if (!world.setBlockState(pos, next, 3)) return EnumActionResult.FAIL;
      SoundType sound = block.getSoundType(next, world, pos, player);
      world.playSound(player, pos, sound.getPlaceSound(), SoundCategory.BLOCKS,
          (sound.getVolume() + 1) / 2, sound.getPitch() * 0.8F);
      if (!player.capabilities.isCreativeMode) stack.shrink(1);
      return EnumActionResult.SUCCESS;
    }
    return super.onItemUse(player, world, pos, hand, face, hitX, hitY, hitZ);
  }

  @Override
  public boolean canPlaceBlockOnSide(World world, BlockPos pos, EnumFacing side,
      EntityPlayer player, ItemStack stack) {
    IBlockState state = world.getBlockState(pos);
    return state.getBlock() == block && state.getValue(LeafLitterBlock.AMOUNT) < 4
        || super.canPlaceBlockOnSide(world, pos, side, player, stack);
  }
}
