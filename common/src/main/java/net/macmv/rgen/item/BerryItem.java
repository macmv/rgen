package net.macmv.rgen.item;

import net.minecraft.block.Block;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.ItemFood;
import net.minecraft.item.ItemStack;
import net.minecraft.util.EnumActionResult;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.EnumHand;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;

/** Food that also plants its matching berry bush. */
public class BerryItem extends ItemFood {
  private final Block bush;

  public BerryItem(Block bush) {
    super(2, 0.1F, false);
    this.bush = bush;
  }

  @Override
  public EnumActionResult onItemUse(EntityPlayer player, World world, BlockPos pos, EnumHand hand,
      EnumFacing side, float hitX, float hitY, float hitZ) {
    if (side != EnumFacing.UP) return EnumActionResult.FAIL;
    BlockPos target = pos.up();
    ItemStack stack = player.getHeldItem(hand);
    if (!player.canPlayerEdit(target, side, stack) || !world.isAirBlock(target)
        || !bush.canPlaceBlockAt(world, target)) return EnumActionResult.FAIL;
    if (!world.isRemote) {
      world.setBlockState(target, bush.getDefaultState(), 3);
      if (!player.capabilities.isCreativeMode) stack.shrink(1);
    }
    return EnumActionResult.SUCCESS;
  }
}
