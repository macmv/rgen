// # only v12 #

package net.macmv.rgen.block;

import net.minecraft.util.EnumFacing;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;

public class ScorchedDirtBlock extends GraveDirtBlock {
  public ScorchedDirtBlock(BlockSettings settings) {
    super(settings);
  }

  @Override
  public boolean isFireSource(World world, BlockPos pos, EnumFacing side) {
    return side == EnumFacing.UP;
  }
}
