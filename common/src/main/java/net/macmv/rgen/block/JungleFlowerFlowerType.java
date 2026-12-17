package net.macmv.rgen.block;

import net.minecraft.block.state.IBlockState;
import net.minecraft.util.math.AxisAlignedBB;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.IBlockAccess;
import net.minecraft.util.math.Vec3d;

public class JungleFlowerFlowerType extends JungleFlower {

    private static final AxisAlignedBB ALLIUM_AABB = new AxisAlignedBB(
            0.125D, 0.0D, 0.125D,
            0.875D, 0.8125D, 0.875D
    );

    private final double horizontalOffsetScale;
    private final EnumOffsetType offsetType;

    public JungleFlowerFlowerType(BlockSettings settings) {
        this(settings, 0.25D, EnumOffsetType.XZ);
    }

    public JungleFlowerFlowerType(BlockSettings settings, double maxHorizontalOffset, EnumOffsetType offsetType) {
        super(settings);
        this.offsetType = offsetType;
        this.horizontalOffsetScale = maxHorizontalOffset / 0.25D;
    }

    @Override
    public Vec3d getOffset(IBlockState state, IBlockAccess world, BlockPos pos) {
        Vec3d offset = super.getOffset(state, world, pos);
        return new Vec3d(offset.x * horizontalOffsetScale, offset.y, offset.z * horizontalOffsetScale);
    }

    @Override
    public AxisAlignedBB getBoundingBox(IBlockState state, IBlockAccess worldIn, BlockPos pos) {
        return ALLIUM_AABB;
    }

    @Override
    public EnumOffsetType getOffsetType() {
        return offsetType;
    }
}
