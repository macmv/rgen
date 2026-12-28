// # only v12 #

package net.macmv.rgen.entity;

import javax.annotation.Nullable;
import net.minecraft.entity.Entity;
import net.minecraft.entity.EntityCreature;
import net.minecraft.entity.EntityLivingBase;
import net.minecraft.entity.IEntityLivingData;
import net.minecraft.entity.SharedMonsterAttributes;
import net.minecraft.entity.ai.EntityAIAttackMelee;
import net.minecraft.entity.ai.EntityAIHurtByTarget;
import net.minecraft.entity.ai.EntityAILookIdle;
import net.minecraft.entity.ai.EntityAINearestAttackableTarget;
import net.minecraft.entity.ai.EntityAIWanderAvoidWater;
import net.minecraft.entity.ai.EntityAIWatchClosest;
import net.minecraft.entity.monster.IMob;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.init.Blocks;
import net.minecraft.init.Items;
import net.minecraft.inventory.EntityEquipmentSlot;
import net.minecraft.item.ItemStack;
import net.minecraft.util.DamageSource;
import net.minecraft.world.DifficultyInstance;
import net.minecraft.world.World;

public class MycotianEntity extends EntityCreature {
    public MycotianEntity(World world) {
        super(world);
        setSize(0.5F, 0.75F);
    }

    @Override
    protected void applyEntityAttributes() {
        super.applyEntityAttributes();
        getEntityAttribute(SharedMonsterAttributes.MOVEMENT_SPEED).setBaseValue(0.28D);
        getAttributeMap().registerAttribute(SharedMonsterAttributes.ATTACK_DAMAGE).setBaseValue(1.0D);
    }

    @Override
    protected void initEntityAI() {
        tasks.addTask(0, new EntityAIAttackMelee(this, 0.85D, true));
        EntityAIWanderAvoidWater wander = new EntityAIWanderAvoidWater(this, 0.6D);
        wander.setExecutionChance(120);
        tasks.addTask(1, wander);
        tasks.addTask(2, new EntityAIWatchClosest(this, EntityPlayer.class, 6.0F));
        tasks.addTask(3, new EntityAILookIdle(this));

        targetTasks.addTask(1, new EntityAIHurtByTarget(this, false));
        targetTasks.addTask(2, new EntityAINearestAttackableTarget<>(
            this, EntityLivingBase.class, 10, true, false, this::shouldAttackOnSight));
    }

    private boolean shouldAttackOnSight(EntityLivingBase target) {
        if (target instanceof MycotianEntity) {
            MycotianEntity other = (MycotianEntity) target;
            return other != this && (isRival(other) || other.isRival(this));
        }
        return target instanceof IMob;
    }

    protected boolean isRival(MycotianEntity other) {
        return false;
    }

    @Override
    public IEntityLivingData onInitialSpawn(DifficultyInstance difficulty, @Nullable IEntityLivingData data) {
        IEntityLivingData spawnData = super.onInitialSpawn(difficulty, data);
        setItemStackToSlot(EntityEquipmentSlot.MAINHAND, new ItemStack(Items.WOODEN_AXE));
        setItemStackToSlot(EntityEquipmentSlot.OFFHAND, new ItemStack(Blocks.RED_MUSHROOM));
        return spawnData;
    }

    @Override
    public boolean attackEntityAsMob(Entity target) {
        float damage = (float) getEntityAttribute(SharedMonsterAttributes.ATTACK_DAMAGE).getAttributeValue();
        if (!target.attackEntityFrom(DamageSource.causeMobDamage(this), damage)) {
            return false;
        }
        applyEnchantments(this, target);
        return true;
    }
}
