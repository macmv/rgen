// # only v12 #

package net.macmv.rgen.entity;

import net.macmv.rgen.RGen;
import net.macmv.rgen.entity.model.Mycotians;
import net.minecraft.client.renderer.GlStateManager;
import net.minecraft.client.renderer.entity.RenderLiving;
import net.minecraft.client.renderer.entity.RenderManager;
import net.minecraft.client.renderer.entity.layers.LayerHeldItem;
import net.minecraft.util.EnumHandSide;
import net.minecraft.util.ResourceLocation;
import net.minecraft.util.math.MathHelper;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;

@SideOnly(Side.CLIENT)
final class MycotianRenderer extends RenderLiving<MycotianEntity> {
  private static final ResourceLocation TEXTURE = new ResourceLocation(RGen.MOD_ID, "textures/entities/mycotians_red.png");

  MycotianRenderer(RenderManager manager) {
    super(manager, new Mycotians(), 0.25F);
    addLayer(new LayerHeldItem(this) {
      @Override
      protected void translateToHand(EnumHandSide side) {
        ((Mycotians) getMainModel()).postRenderArm(side, 0.0625F);
        // Keep the vanilla grip offset scaled to our three-pixel arm while enlarging the item.
        float armScale = 0.3F;
        float itemScale = 0.6F;
        float gripAdjustment = armScale - itemScale;
        float gripX = side == EnumHandSide.LEFT ? 0.0625F : -0.0625F;
        GlStateManager.translate(gripX * gripAdjustment, 0.625F * gripAdjustment, -0.125F * gripAdjustment);
        GlStateManager.scale(itemScale, itemScale, itemScale);
      }
    });
  }

  @Override
  protected ResourceLocation getEntityTexture(MycotianEntity entity) {
    return TEXTURE;
  }

  @Override
  protected void applyRotations(MycotianEntity entity, float age, float bodyYaw, float partialTicks) {
    double dx = entity.posX - entity.prevPosX;
    double dz = entity.posZ - entity.prevPosZ;
    double distance = Math.sqrt(dx * dx + dz * dz);
    if (entity.onGround && !entity.isRiding() && entity.deathTime == 0 && distance > 0.005D) {
      float travelYaw = (float) Math.toDegrees(MathHelper.atan2(dz, dx)) - 90.0F;
      // Blend back to vanilla body yaw as walking slows or stops.
      float blend = MathHelper.clamp((float) ((distance - 0.005D) / 0.025D), 0.0F, 1.0F) * 0.9F;
      bodyYaw += MathHelper.wrapDegrees(travelYaw - bodyYaw) * blend;
    }
    super.applyRotations(entity, age, bodyYaw, partialTicks);
  }
}
