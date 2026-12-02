package net.macmv.rgen.block;

import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.item.Item;
import net.minecraft.util.BlockRenderLayer;
import net.minecraft.util.EnumFacing;
import net.minecraft.world.IBlockAccess;
import net.minecraftforge.common.EnumPlantType;
import net.minecraftforge.common.IPlantable;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;
import net.macmv.rgen.item.RItems;

import java.util.Random;

public class PeatBlock extends Block {
  private final boolean covered;

  public PeatBlock(boolean covered) {
    super(Material.GROUND);
    this.covered = covered;
    setHardness(0.6F);
    setSoundType(SoundType.GROUND);
    setHarvestLevel("shovel", 0);
  }

  @Override public BlockRenderLayer getBlockLayer() {
    return covered ? BlockRenderLayer.CUTOUT_MIPPED : BlockRenderLayer.SOLID;
  }

  @Override
  public boolean canSustainPlant(IBlockState state, IBlockAccess world, BlockPos pos,
      EnumFacing direction, IPlantable plant) {
    if (!covered || direction != EnumFacing.UP) return false;
    EnumPlantType type = plant.getPlantType(world, pos.up());
    return type == EnumPlantType.Plains || type == EnumPlantType.Cave;
  }

  @Override public Item getItemDropped(IBlockState state, Random random, int fortune) {
    return RItems.PEAT_SOD;
  }

  @Override public int quantityDropped(Random random) { return 4; }

  @Override
  public boolean canSilkHarvest(World world, BlockPos pos, IBlockState state, EntityPlayer player) {
    return covered;
  }
}
