package net.macmv.rgen.block;

import net.macmv.rgen.item.RItems;
import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.PropertyEnum;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.creativetab.CreativeTabs;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.init.Items;
import net.minecraft.item.ItemStack;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.EnumHand;
import net.minecraft.util.IStringSerializable;
import net.minecraft.util.NonNullList;
import net.minecraft.util.SoundCategory;
import net.minecraft.init.SoundEvents;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.World;

/** One block with an uncarved state and four carved facing states. */
public class GreenPumpkinBlock extends Block {
  public static final PropertyEnum<Carving> CARVING = PropertyEnum.create("carving", Carving.class);

  public GreenPumpkinBlock() {
    super(Material.GOURD);
    setDefaultState(blockState.getBaseState().withProperty(CARVING, Carving.UNCARVED));
    setHardness(1.0F);
    setSoundType(SoundType.WOOD);
    setCreativeTab(RCreativeTabs.DECORATIONS);
  }

  @Override
  public boolean canPlaceBlockAt(World world, BlockPos pos) {
    return world.getBlockState(pos).getBlock().isReplaceable(world, pos)
        && world.isSideSolid(pos.down(), EnumFacing.UP);
  }

  @Override
  public boolean onBlockActivated(World world, BlockPos pos, IBlockState state, EntityPlayer player,
      EnumHand hand, EnumFacing side, float hitX, float hitY, float hitZ) {
    ItemStack held = player.getHeldItem(hand);
    if (state.getValue(CARVING) != Carving.UNCARVED || held.getItem() != Items.SHEARS) {
      return false;
    }
    if (!world.isRemote) {
      Carving facing = Carving.fromFacing(player.getHorizontalFacing().getOpposite());
      world.setBlockState(pos, state.withProperty(CARVING, facing), 3);
      world.playSound(null, pos, SoundEvents.ENTITY_SHEEP_SHEAR, SoundCategory.BLOCKS, 1.0F, 1.0F);
      spawnAsEntity(world, pos, new ItemStack(RItems.GREEN_PUMPKIN_SEEDS, 4));
      held.damageItem(1, player);
    }
    return true;
  }

  @Override
  public IBlockState getStateForPlacement(World world, BlockPos pos, EnumFacing side,
      float hitX, float hitY, float hitZ, int meta, EntityLivingBase placer) {
    return getDefaultState().withProperty(CARVING,
        meta == 0 ? Carving.UNCARVED : Carving.fromFacing(placer.getHorizontalFacing().getOpposite()));
  }

  @Override
  public IBlockState getStateFromMeta(int meta) {
    return getDefaultState().withProperty(CARVING, Carving.fromMeta(meta));
  }

  @Override
  public int getMetaFromState(IBlockState state) {
    return state.getValue(CARVING).meta;
  }

  @Override
  public int damageDropped(IBlockState state) {
    return state.getValue(CARVING) == Carving.UNCARVED ? 0 : 1;
  }

  @Override
  public void getSubBlocks(CreativeTabs tab, NonNullList<ItemStack> items) {
    items.add(new ItemStack(this, 1, 0));
    items.add(new ItemStack(this, 1, 1));
  }

  @Override
  protected BlockStateContainer createBlockState() {
    return new BlockStateContainer(this, CARVING);
  }

  public enum Carving implements IStringSerializable {
    UNCARVED(0, "uncarved"), NORTH(1, "north"), EAST(2, "east"), SOUTH(3, "south"), WEST(4, "west");

    public final int meta;
    private final String name;

    Carving(int meta, String name) {
      this.meta = meta;
      this.name = name;
    }

    @Override
    public String getName() {
      return name;
    }

    public static Carving fromMeta(int meta) {
      return meta >= 0 && meta < values().length ? values()[meta] : UNCARVED;
    }

    public static Carving fromFacing(EnumFacing facing) {
      switch (facing) {
        case EAST: return EAST;
        case SOUTH: return SOUTH;
        case WEST: return WEST;
        default: return NORTH;
      }
    }
  }
}
