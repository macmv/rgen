// Made with Blockbench 5.1.3
// Exported for Minecraft version 1.7 - 1.12
// Paste this class into your mod and generate all required imports

package net.macmv.rgen.entity.model;

import net.minecraft.client.model.ModelBase;
import net.minecraft.client.model.ModelBox;
import net.minecraft.client.model.ModelRenderer;
import net.minecraft.entity.Entity;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.util.EnumHandSide;
import net.minecraft.util.math.MathHelper;

public class Mycotians extends ModelBase {
	private final ModelRenderer LegA;
	private final ModelRenderer LegA_r1;
	private final ModelRenderer LebB;
	private final ModelRenderer LegB_r1;
	private final ModelRenderer upperBody;
	private final ModelRenderer Hat;
	private final ModelRenderer Hat_r1;
	private final ModelRenderer Body;
	private final ModelRenderer Body_r1;
	private final ModelRenderer ArmB;
	private final ModelRenderer ArmB_r1;
	private final ModelRenderer ArmA;
	private final ModelRenderer ArmA_r1;

	public Mycotians() {
		textureWidth = 32;
		textureHeight = 32;

		LegA = new ModelRenderer(this);
		LegA.setRotationPoint(-1.0F, 22.0F, 0.0F);


		LegA_r1 = new ModelRenderer(this);
		LegA_r1.setRotationPoint(0.0F, 0.0F, 0.0F);
		LegA.addChild(LegA_r1);
		setRotationAngle(LegA_r1, 0.0F, 0.0436F, 0.0F);
		LegA_r1.cubeList.add(new ModelBox(LegA_r1, 24, 23, -1.0F, 0.0F, -1.0F, 2, 2, 2, 0.0F, false));

		LebB = new ModelRenderer(this);
		LebB.setRotationPoint(1.0F, 22.0F, 0.0F);


		LegB_r1 = new ModelRenderer(this);
		LegB_r1.setRotationPoint(0.0F, 0.0F, 0.0F);
		LebB.addChild(LegB_r1);
		setRotationAngle(LegB_r1, 0.0F, 0.0436F, 0.0F);
		LegB_r1.cubeList.add(new ModelBox(LegB_r1, 0, 25, -1.0F, 0.0F, -1.0F, 2, 2, 2, 0.0F, false));

		upperBody = new ModelRenderer(this);
		upperBody.setRotationPoint(0.0F, 22.0F, 0.0F);


		Hat = new ModelRenderer(this);
		Hat.setRotationPoint(3.0F, -5.0F, -3.0F);
		upperBody.addChild(Hat);


		Hat_r1 = new ModelRenderer(this);
		Hat_r1.setRotationPoint(0.0F, 0.0F, 0.0F);
		Hat.addChild(Hat_r1);
		setRotationAngle(Hat_r1, 0.0F, 0.0436F, 0.0F);
		Hat_r1.cubeList.add(new ModelBox(Hat_r1, 0, 0, -7.0F, -5.0F, -1.0F, 8, 5, 8, 0.0F, false));

		Body = new ModelRenderer(this);
		Body.setRotationPoint(2.0F, 0.0F, -2.0F);
		upperBody.addChild(Body);


		Body_r1 = new ModelRenderer(this);
		Body_r1.setRotationPoint(0.0F, 0.0F, 0.0F);
		Body.addChild(Body_r1);
		setRotationAngle(Body_r1, 0.0F, 0.0436F, 0.0F);
		Body_r1.cubeList.add(new ModelBox(Body_r1, 0, 13, -5.0F, -6.0F, -1.0F, 6, 6, 6, 0.0F, false));

		ArmB = new ModelRenderer(this);
		ArmB.setRotationPoint(3.0F, -3.0F, 0.0F);
		upperBody.addChild(ArmB);


		ArmB_r1 = new ModelRenderer(this);
		ArmB_r1.setRotationPoint(0.0F, 3.0F, 0.0F);
		ArmB.addChild(ArmB_r1);
		setRotationAngle(ArmB_r1, 0.0F, 0.0436F, 0.0F);
		ArmB_r1.cubeList.add(new ModelBox(ArmB_r1, 24, 18, -1.0F, -3.0F, -1.0F, 2, 3, 2, 0.0F, false));

		ArmA = new ModelRenderer(this);
		ArmA.setRotationPoint(-3.0F, -3.0F, 0.0F);
		upperBody.addChild(ArmA);


		ArmA_r1 = new ModelRenderer(this);
		ArmA_r1.setRotationPoint(0.0F, 3.0F, 0.0F);
		ArmA.addChild(ArmA_r1);
		setRotationAngle(ArmA_r1, 0.0F, 0.0436F, 0.0F);
		ArmA_r1.cubeList.add(new ModelBox(ArmA_r1, 24, 13, -1.0F, -3.0F, -1.0F, 2, 3, 2, 0.0F, false));
	}

	@Override
	public void setRotationAngles(float limbSwing, float limbSwingAmount,
	                              float ageInTicks, float netHeadYaw, float headPitch,
	                              float scaleFactor, Entity entity) {
		float cycles = limbSwing * 0.27F;
		float phase = cycles - (float) Math.floor(cycles);
		float pose = 4.0F * Math.abs(phase - 0.5F) - 1.0F;
		float walkAmount = MathHelper.clamp(limbSwingAmount / 0.24F, 0.0F, 1.0F);
		float legSwing = (float) Math.toRadians(22.5) * pose * walkAmount;
		float armSwing = (float) Math.toRadians(12.5) * pose * walkAmount;

		// Positive pitch looks down. Reduce the lean while walking.
		float lookWeight = 1.0F - 0.5F * walkAmount;
		float lookUp = MathHelper.clamp(-headPitch / 35.0F, 0.0F, 1.0F) * lookWeight;
		float lookDown = MathHelper.clamp(headPitch / 35.0F, 0.0F, 1.0F) * lookWeight;
		float armWalkWeight = 1.0F - lookUp - lookDown;

		upperBody.rotateAngleX = (float) Math.toRadians(-30.0 * lookUp + 25.0 * lookDown);
		upperBody.rotationPointY = 22.0F + 0.2F * lookUp;
		upperBody.rotationPointZ = 0.75F * lookDown;
		LegA.rotateAngleX = -legSwing;
		LebB.rotateAngleX = legSwing;
		ArmA.rotateAngleX = armSwing * armWalkWeight + (float) Math.toRadians(32.5 * lookUp);
		ArmB.rotateAngleX = -armSwing * armWalkWeight + (float) Math.toRadians(32.5 * lookUp - 50.0 * lookDown);
		Hat.rotationPointY = -5.0F + 0.25F * (1.0F - pose) * 0.5F * walkAmount;

		if (entity instanceof EntityLivingBase) {
			EntityLivingBase mob = (EntityLivingBase) entity;
			ModelRenderer mainArm = armForSide(mob.getPrimaryHand());
			if (!mob.getHeldItemMainhand().isEmpty()) {
				mainArm.rotateAngleX -= 0.17F;
			}
			mainArm.rotateAngleX -= 1.15F * MathHelper.sin(swingProgress * (float) Math.PI);
		}
	}

	public void postRenderArm(EnumHandSide side, float scale) {
		upperBody.postRender(scale);
		armForSide(side).postRender(scale);
	}

	private ModelRenderer armForSide(EnumHandSide side) {
		return side == EnumHandSide.RIGHT ? ArmA : ArmB;
	}

	@Override
	public void render(Entity entity, float f, float f1, float f2, float f3, float f4, float f5) {
		LegA.render(f5);
		LebB.render(f5);
		upperBody.render(f5);
	}

	public void setRotationAngle(ModelRenderer modelRenderer, float x, float y, float z) {
		modelRenderer.rotateAngleX = x;
		modelRenderer.rotateAngleY = y;
		modelRenderer.rotateAngleZ = z;
	}
}
