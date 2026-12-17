package net.macmv.rgen.item;

import net.minecraft.block.Block;
import net.minecraft.item.ItemBlock;
import net.minecraft.item.ItemStack;

/** Keeps the carved state when a green pumpkin is picked up. */
public class GreenPumpkinItem extends ItemBlock {
  public GreenPumpkinItem(Block block) {
    super(block);
    setHasSubtypes(true);
  }

  @Override
  public int getMetadata(int damage) {
    return damage;
  }

  @Override
  public String getUnlocalizedName(ItemStack stack) {
    return super.getUnlocalizedName() + (stack.getMetadata() == 0 ? "" : ".carved");
  }
}
