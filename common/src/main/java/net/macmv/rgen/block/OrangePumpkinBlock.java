package net.macmv.rgen.block;

import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;

/** An uncarved pumpkin that can only be grown through world generation. */
public class OrangePumpkinBlock extends Block {
  public OrangePumpkinBlock() {
    super(Material.GOURD);
    setHardness(1.0F);
    setSoundType(SoundType.WOOD);
    setCreativeTab(RCreativeTabs.DECORATIONS);
  }

  @Override
  public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return world.getBlockState(pos).getBlock().isReplaceable(world, pos)
        && world.isSideSolid(pos.down(), EnumFacing.UP);
  }
}
