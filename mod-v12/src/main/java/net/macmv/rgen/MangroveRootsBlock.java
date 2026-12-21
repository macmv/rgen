package net.macmv.rgen;

import net.macmv.rgen.tab.RCreativeTabs;
import net.minecraft.block.Block;
import net.minecraft.block.BlockLiquid;
import net.minecraft.block.SoundType;
import net.minecraft.block.material.Material;
import net.minecraft.block.properties.PropertyBool;
import net.minecraft.block.state.BlockStateContainer;
import net.minecraft.block.state.IBlockState;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.init.Blocks;
import net.minecraft.init.Items;
import net.minecraft.init.SoundEvents;
import net.minecraft.item.Item;
import net.minecraft.item.ItemStack;
import net.minecraft.util.BlockRenderLayer;
import net.minecraft.util.EnumFacing;
import net.minecraft.util.SoundCategory;
import net.minecraft.util.math.BlockPos;
import net.minecraft.util.math.RayTraceResult;
import net.minecraft.world.Explosion;
import net.minecraft.world.IBlockAccess;
import net.minecraft.world.World;
import net.minecraftforge.client.MinecraftForgeClient;
import net.minecraftforge.common.property.IExtendedBlockState;
import net.minecraftforge.common.property.IUnlistedProperty;
import net.minecraftforge.event.entity.player.FillBucketEvent;
import net.minecraftforge.fluids.BlockFluidBase;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.eventhandler.Event;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;

@Mod.EventBusSubscriber(modid = RGen.MOD_ID)
public final class MangroveRootsBlock extends Block {
  static final PropertyBool WATERLOGGED = PropertyBool.create("waterlogged");

  public MangroveRootsBlock() {
    super(Material.WOOD);
    setDefaultState(blockState.getBaseState().withProperty(WATERLOGGED, false).withProperty(BlockLiquid.LEVEL, 0));
    setRegistryName("rgen", "mangrove_roots");
    setUnlocalizedName("rgen.mangrove_roots");
    setCreativeTab(RCreativeTabs.BUILDING_BLOCKS);
    setHardness(0.7F);
    setSoundType(SoundType.WOOD);
    setLightOpacity(1);
  }

  @Override protected BlockStateContainer createBlockState() {
    // Vanilla reads LEVEL from any neighbor reporting water material. The water held here is always a source.
    return new BlockStateContainer.Builder(this).add(WATERLOGGED, BlockLiquid.LEVEL)
        .add(BlockFluidBase.FLUID_RENDER_PROPS.toArray(new IUnlistedProperty<?>[0])).build();
  }

  @Override public int getMetaFromState(IBlockState state) { return state.getValue(WATERLOGGED) ? 1 : 0; }
  @Override public IBlockState getStateFromMeta(int meta) { return getDefaultState().withProperty(WATERLOGGED, (meta & 1) != 0); }
  @Override public Material getMaterial(IBlockState state) { return state.getValue(WATERLOGGED) ? Material.WATER : Material.WOOD; }
  @Override public boolean isReplaceable(IBlockAccess world, BlockPos pos) { return false; }
  @Override public boolean isOpaqueCube(IBlockState state) { return false; }
  @Override public boolean isFullCube(IBlockState state) { return false; }

  @Override public IBlockState getStateForPlacement(World world, BlockPos pos, EnumFacing side, float x, float y,
      float z, int meta, EntityLivingBase placer) {
    IBlockState previous = world.getBlockState(pos);
    boolean source = (previous.getBlock() == Blocks.WATER || previous.getBlock() == Blocks.FLOWING_WATER)
        && previous.getValue(BlockLiquid.LEVEL) == 0;
    return getDefaultState().withProperty(WATERLOGGED, source);
  }

  @SubscribeEvent
  public static void useBucket(FillBucketEvent event) {
    RayTraceResult hit = event.getTarget();
    if (hit == null || hit.typeOfHit != RayTraceResult.Type.BLOCK) return;
    World world = event.getWorld();
    BlockPos pos = hit.getBlockPos();
    IBlockState state = world.getBlockState(pos);
    if (!(state.getBlock() instanceof MangroveRootsBlock)) return;
    ItemStack held = event.getEmptyBucket();
    Item item = held.getItem();
    boolean fillRoots = item == Items.WATER_BUCKET;
    if (fillRoots ? state.getValue(WATERLOGGED) : item != Items.BUCKET || !state.getValue(WATERLOGGED)) return;

    EntityPlayer player = event.getEntityPlayer();
    if (!world.isBlockModifiable(player, pos) || !player.canPlayerEdit(pos, hit.sideHit, held)
        || (fillRoots && world.provider.doesWaterVaporize())) {
      event.setCanceled(true);
      return;
    }
    if (!world.isRemote) {
      if (!world.setBlockState(pos, state.withProperty(WATERLOGGED, fillRoots), 3)) {
        event.setCanceled(true);
        return;
      }
      world.playSound(null, pos, fillRoots ? SoundEvents.ITEM_BUCKET_EMPTY : SoundEvents.ITEM_BUCKET_FILL,
          SoundCategory.BLOCKS, 1, 1);
    }
    // Forge handles the stack exchange, full inventories and creative mode.
    event.setFilledBucket(new ItemStack(fillRoots ? Items.BUCKET : Items.WATER_BUCKET));
    event.setResult(Event.Result.ALLOW);
  }

  @Override public boolean removedByPlayer(IBlockState state, World world, BlockPos pos, EntityPlayer player, boolean harvest) {
    if (!state.getValue(WATERLOGGED)) return super.removedByPlayer(state, world, pos, player, harvest);
    onBlockHarvested(world, pos, state, player);
    return world.setBlockState(pos, Blocks.FLOWING_WATER.getDefaultState(), world.isRemote ? 11 : 3);
  }

  @Override public void onBlockExploded(World world, BlockPos pos, Explosion explosion) {
    if (world.getBlockState(pos).getValue(WATERLOGGED)) {
      world.setBlockState(pos, Blocks.FLOWING_WATER.getDefaultState(), 3);
      onBlockDestroyedByExplosion(world, pos, explosion);
    } else {
      super.onBlockExploded(world, pos, explosion);
    }
  }

  @SideOnly(Side.CLIENT)
  @Override public boolean canRenderInLayer(IBlockState state, BlockRenderLayer layer) {
    return layer == BlockRenderLayer.CUTOUT || (layer == BlockRenderLayer.TRANSLUCENT && state.getValue(WATERLOGGED));
  }

  @SideOnly(Side.CLIENT)
  @Override public boolean shouldSideBeRendered(IBlockState state, IBlockAccess world, BlockPos pos, EnumFacing side) {
    if (MinecraftForgeClient.getRenderLayer() == BlockRenderLayer.TRANSLUCENT) {
      return Blocks.WATER.getDefaultState().shouldSideBeRendered(world, pos, side);
    }
    return super.shouldSideBeRendered(state, world, pos, side);
  }

  @SideOnly(Side.CLIENT)
  @Override public IBlockState getExtendedState(IBlockState state, IBlockAccess world, BlockPos pos) {
    if (!state.getValue(WATERLOGGED) || MinecraftForgeClient.getRenderLayer() != BlockRenderLayer.TRANSLUCENT) return state;
    IExtendedBlockState fluid = (IExtendedBlockState) state;
    fluid = fluid.withProperty(BlockFluidBase.FLOW_DIRECTION, BlockLiquid.getSlopeAngle(world, pos, Material.WATER, state));
    for (int i = 0; i < 4; i++) {
      BlockPos corner = pos.add(i >= 2 ? 1 : 0, 0, i == 1 || i == 2 ? 1 : 0);
      fluid = fluid.withProperty(BlockFluidBase.LEVEL_CORNERS[i], waterHeightAtCorner(world, corner));
    }
    return fluid;
  }

  // Share each corner with the same four cells sampled by vanilla's BlockFluidRenderer.
  @SideOnly(Side.CLIENT)
  private static float waterHeightAtCorner(IBlockAccess world, BlockPos corner) {
    float depth = 0;
    int samples = 0;
    for (int dx = -1; dx <= 0; dx++) {
      for (int dz = -1; dz <= 0; dz++) {
        BlockPos cell = corner.add(dx, 0, dz);
        if (world.getBlockState(cell.up()).getMaterial() == Material.WATER) return 1;
        IBlockState neighbor = world.getBlockState(cell);
        if (neighbor.getMaterial() == Material.WATER && neighbor.getPropertyKeys().contains(BlockLiquid.LEVEL)) {
          int level = neighbor.getValue(BlockLiquid.LEVEL);
          int weight = level == 0 || level >= 8 ? 11 : 1;
          depth += weight * BlockLiquid.getLiquidHeightPercent(level);
          samples += weight;
        } else if (!neighbor.getMaterial().isSolid()) {
          depth++;
          samples++;
        }
      }
    }
    return 1 - depth / samples;
  }
}
