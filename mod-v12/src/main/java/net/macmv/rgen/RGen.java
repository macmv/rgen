package net.macmv.rgen;

import net.macmv.rgen.block.RBlocks;
import net.macmv.rgen.entity.REntities;
import net.macmv.rgen.item.RItems;
import net.macmv.rgen.rust.NativeLoader;
import net.macmv.rgen.rust.RustGenerator;
import net.macmv.rgen.world.RGenWorldType;
import net.minecraft.block.Block;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiButton;
import net.minecraft.client.gui.GuiIngameMenu;
import net.minecraft.item.Item;
import net.minecraft.item.crafting.IRecipe;
import net.minecraft.item.ItemStack;
import net.minecraft.init.Blocks;
import net.minecraftforge.fml.common.registry.GameRegistry;
import net.minecraft.server.integrated.IntegratedServer;
import net.minecraftforge.client.event.GuiScreenEvent;
import net.minecraftforge.client.event.ModelRegistryEvent;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.event.RegistryEvent;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.SidedProxy;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.event.FMLPreInitializationEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.InputEvent;
import net.minecraftforge.fml.common.registry.EntityEntry;
import net.minecraftforge.fml.relauncher.Side;
import net.minecraftforge.fml.relauncher.SideOnly;
import net.minecraftforge.registries.IForgeRegistry;
import org.apache.logging.log4j.LogManager;
import org.apache.logging.log4j.Logger;
import org.lwjgl.input.Keyboard;

@Mod(modid = RGen.MOD_ID, version = RGen.VERSION)
@Mod.EventBusSubscriber(value = Side.CLIENT, modid = RGen.MOD_ID)
public class RGen {
  public static final String MOD_ID = "rgen";
  public static final String VERSION = "1.0";
  public static Logger LOG = LogManager.getLogger(RGen.MOD_ID);

  public static RGenWorldType RGEN_WORLD_TYPE;

  @SidedProxy(clientSide = "net.macmv.rgen.RClientProxy", serverSide = "net.macmv.rgen.RCommonProxy")
  public static RCommonProxy proxy;

  @Mod.EventHandler
  public void preInit(FMLPreInitializationEvent e) {
    MinecraftForge.EVENT_BUS.register(this);
    MinecraftForge.EVENT_BUS.register(new net.macmv.rgen.world.DevNoPersist());

    RGEN_WORLD_TYPE = new RGenWorldType();

    proxy.preInit();
  }

  @Mod.EventHandler
  public void init(FMLInitializationEvent e) {
    proxy.init();
    PowderSnowContent.init();
    GameRegistry.addSmelting(new ItemStack(Blocks.DIRT, 1, 0), new ItemStack(RItems.SCORCHED_DIRT, 1, 1), 0.1F);
    GameRegistry.addSmelting(new ItemStack(Blocks.LEAVES, 1, 0), new ItemStack(RItems.OAK_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(RItems.LEAVES3, 1, 1), new ItemStack(RItems.RED_SEASONAL_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(RItems.LEAVES3, 1, 2), new ItemStack(RItems.ORANGE_SEASONAL_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(RItems.LEAVES3, 1, 3), new ItemStack(RItems.YELLOW_SEASONAL_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(RItems.LEAVES, 1, 0), new ItemStack(RItems.FIR_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(Blocks.LEAVES, 1, 1), new ItemStack(RItems.SPRUCE_LEAF_LITTER), 0.1F);
    GameRegistry.addSmelting(new ItemStack(RItems.PEAT_SOD), new ItemStack(RItems.DRIED_PEAT), 0.1F);
    GameRegistry.registerFuelHandler(stack -> {
      Item item = stack.getItem();
      if (item == RItems.DRIED_PEAT) return 1600;
      return item == RItems.OAK_LEAF_LITTER || item == RItems.RED_SEASONAL_LEAF_LITTER
          || item == RItems.ORANGE_SEASONAL_LEAF_LITTER || item == RItems.YELLOW_SEASONAL_LEAF_LITTER
          || item == RItems.FIR_LEAF_LITTER || item == RItems.SPRUCE_LEAF_LITTER
          ? 100 : 0;
    });
  }

  @SubscribeEvent
  public void registerBlocks(RegistryEvent.Register<Block> event) {
    IForgeRegistry<Block> reg = event.getRegistry();

    RBlocks.registerBlocks(reg);
    MudContent.registerBlocks(reg);
    ReedsContent.registerBlocks(reg);
    ElephantGrassContent.registerBlocks(reg);
    GlasswortContent.registerBlocks(reg);
    PowderSnowContent.registerBlocks(reg);
    BrittleIceContent.registerBlocks(reg);
  }

  @SubscribeEvent
  public void registerItems(RegistryEvent.Register<Item> event) {
    IForgeRegistry<Item> reg = event.getRegistry();

    RItems.registerItems(reg);
    MudContent.registerItems(reg);
    ReedsContent.registerItems(reg);
    ElephantGrassContent.registerItems(reg);
    GlasswortContent.registerItems(reg);
    PowderSnowContent.registerItems(reg);
    BrittleIceContent.registerItems(reg);
  }

  @SideOnly(Side.CLIENT)
  @SubscribeEvent
  public static void registerModels(ModelRegistryEvent event) {
    RBlocks.registerModels();
    RItems.registerModels();
    MudContent.registerModels();
    ReedsContent.registerModels();
    ElephantGrassContent.registerModels();
    GlasswortContent.registerModels();
    PowderSnowContent.registerModels();
    BrittleIceContent.registerModels();
  }

  @SubscribeEvent
  public static void registerEntities(RegistryEvent.Register<EntityEntry> event) {
    IForgeRegistry<EntityEntry> reg = event.getRegistry();

    REntities.registerEntities(reg);
  }

  @SubscribeEvent
  public void registerRecipes(RegistryEvent.Register<IRecipe> event) {
    event.getRegistry().register(new MudBottleRecipe());
  }

  @SideOnly(Side.CLIENT)
  @SubscribeEvent
  public static void renderDebugText(RenderGameOverlayEvent.Text event) {
    if (Minecraft.getMinecraft().gameSettings.showDebugInfo && RustGenerator.isActive()) {
      event.getLeft().add("");
      event.getLeft().add("RGen");

      int x = Minecraft.getMinecraft().player.getPosition().getX();
      int y = Minecraft.getMinecraft().player.getPosition().getY();
      int z = Minecraft.getMinecraft().player.getPosition().getZ();

      String[] lines = RustGenerator.getDebugInfo(x, y, z);
      for (String line : lines) {
        event.getLeft().add(line);
      }
    }
  }

  @SideOnly(Side.CLIENT)
  @SubscribeEvent
  public static void onKeyInput(InputEvent.KeyInputEvent event) {
    if (Keyboard.getEventKey() == Keyboard.KEY_EQUALS && Keyboard.getEventKeyState() && RustGenerator.isActive()) {
      System.out.println("Reloading RGen");

      Minecraft minecraft = Minecraft.getMinecraft();
      IntegratedServer server = minecraft.getIntegratedServer();
      if (server == null) {
        System.out.println("Not in singleplayer, skipping.");
      } else {
        server.addScheduledTask(RustGenerator::reload);
      }
    }
  }

  private static final int SETTINGS_BUTTON_ID = 0x72676e; // "rgn"

  // Adds an "RGen Settings" button to the pause menu. This is dev-only: bundled (release) jars
  // can't change settings or regenerate.
  @SideOnly(Side.CLIENT)
  @SubscribeEvent
  public static void on_pause_menu_init(GuiScreenEvent.InitGuiEvent.Post event) {
    if (!(event.getGui() instanceof GuiIngameMenu) || !NativeLoader.isDev() || !RustGenerator.isActive()) {
      return;
    }

    // Put it right below the vanilla "Options..." button (id 0), with the same width. Everything
    // underneath it (Save and Quit) is pushed down to make room.
    GuiButton options = null;
    for (GuiButton b : event.getButtonList()) {
      if (b.id == 0) options = b;
    }
    if (options == null) return;

    int y = options.y + 24;
    for (GuiButton b : event.getButtonList()) {
      if (b.y >= y) b.y += 24;
    }
    event.getButtonList().add(new GuiButton(SETTINGS_BUTTON_ID, options.x, y, options.width, 20, "RGen Settings"));
  }

  @SideOnly(Side.CLIENT)
  @SubscribeEvent
  public static void on_pause_menu_action(GuiScreenEvent.ActionPerformedEvent.Pre event) {
    if (event.getGui() instanceof GuiIngameMenu && event.getButton().id == SETTINGS_BUTTON_ID) {
      Minecraft.getMinecraft().displayGuiScreen(new RGenSettingsScreen(event.getGui()));
    }
  }
}
