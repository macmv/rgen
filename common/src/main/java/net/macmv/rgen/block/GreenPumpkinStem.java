package net.macmv.rgen.block;

import net.macmv.rgen.item.RItems;
import net.minecraft.block.Block;
import net.minecraft.block.BlockStem;
import net.minecraft.item.Item;

/** Vanilla pumpkin stem growth, fruiting, bonemeal, and seed drops for green pumpkins. */
public class GreenPumpkinStem extends BlockStem {
  public GreenPumpkinStem(Block fruit) {
    super(fruit);
  }

  @Override
  protected Item getSeedItem() {
    return RItems.GREEN_PUMPKIN_SEEDS;
  }
}
