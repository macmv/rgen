package net.macmv.rgen.item;

import net.minecraft.block.Block;
import net.minecraft.creativetab.CreativeTabs;
import net.minecraft.item.ItemBlock;
import net.minecraft.item.ItemStack;
import net.minecraft.util.NonNullList;

/** Retains a saved item registry name without exposing a standalone item. */
public class HiddenBlockItem extends ItemBlock {
  public HiddenBlockItem(Block block) {
    super(block);
    setCreativeTab(null);
  }

  @Override
  public void getSubItems(CreativeTabs tab, NonNullList<ItemStack> items) {
    // Creative inventory and JEI both enumerate item variants through this.
  }
}
