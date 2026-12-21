// # only v12 #

package net.macmv.rgen.block;

import net.minecraft.util.EnumFacing;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;

public class FireweedBlock extends JungleFlowerFlowerType {
  public FireweedBlock(BlockSettings settings) {
    super(settings);
  }

  @Override
  public int getFlammability(IBlockAccess world, BlockPos pos, EnumFacing face) {
    return 0;
  }

  @Override
  public int getFireSpreadSpeed(IBlockAccess world, BlockPos pos, EnumFacing face) {
    return 0;
  }
}
