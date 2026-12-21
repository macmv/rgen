package net.macmv.rgen;

import net.macmv.rgen.rust.RustGenerator;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.FontRenderer;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.multiplayer.WorldClient;
import net.minecraft.util.math.BlockPos;
import net.minecraft.world.biome.Biome;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.InputEvent;
import net.minecraftforge.fml.relauncher.Side;
import org.lwjgl.input.Keyboard;

@Mod.EventBusSubscriber(modid = RGen.MOD_ID, value = Side.CLIENT)
public final class RGenDebugOverlay {
  private static final int MARGIN = 6;
  private static final int PANEL_COLOR = 0x90000000;
  private static boolean visible;
  private static BlockPos lastPos;
  private static WorldClient lastWorld;
  private static long nextRefresh;
  private static String[] details;
  private static String originalBiome;

  private RGenDebugOverlay() {}

  @SubscribeEvent
  public static void onKey(InputEvent.KeyInputEvent event) {
    Minecraft mc = Minecraft.getMinecraft();
    if (Keyboard.getEventKey() == Keyboard.KEY_F6 && Keyboard.getEventKeyState()
        && !Keyboard.isRepeatEvent() && mc.currentScreen == null && isRGenWorld(mc)) {
      visible = !visible;
      nextRefresh = 0L;
    }
  }

  @SubscribeEvent
  public static void render(RenderGameOverlayEvent.Post event) {
    Minecraft mc = Minecraft.getMinecraft();
    if (event.getType() != RenderGameOverlayEvent.ElementType.ALL
        || !visible || !isRGenWorld(mc) || mc.gameSettings.hideGUI || mc.gameSettings.showDebugInfo) {
      return;
    }

    BlockPos pos = mc.player.getPosition();
    long now = Minecraft.getSystemTime();
    if (mc.world != lastWorld || !pos.equals(lastPos) || now >= nextRefresh) {
      details = RustGenerator.getDebugOverlay(pos.getX(), pos.getY(), pos.getZ());
      Biome baseline = Biome.getBiome(Byte.toUnsignedInt(RustGenerator.biome_id_at(pos.getX(), pos.getZ())));
      originalBiome = baseline == null ? "Unknown" : baseline.getBiomeName();
      lastPos = pos;
      lastWorld = mc.world;
      nextRefresh = now + 250;
    }
    if (details.length < 8) return;

    String[] top = {
        "Minecraft",
        "XYZ: " + pos.getX() + " / " + pos.getY() + " / " + pos.getZ(),
        "Biome: " + mc.world.getBiome(pos).getBiomeName() + " (" + originalBiome + ")",
        "",
        "RGen",
        details[0], details[1], details[2], details[3]
    };
    String[] bottom = {details[4], details[5], details[6], details[7]};
    FontRenderer font = mc.fontRenderer;
    drawPanel(font, top, MARGIN);
    drawPanel(font, bottom, event.getResolution().getScaledHeight() - 26 - bottom.length * (font.FONT_HEIGHT + 2));
  }

  private static boolean isRGenWorld(Minecraft mc) {
    return mc.player != null && mc.world != null && mc.world.provider.getDimension() == 0
        && mc.world.getWorldInfo().getTerrainType() == RGen.RGEN_WORLD_TYPE && RustGenerator.isActive();
  }

  private static void drawPanel(FontRenderer font, String[] lines, int y) {
    int widest = 0;
    for (String line : lines) widest = Math.max(widest, font.getStringWidth(line));
    int spacing = font.FONT_HEIGHT + 2;
    Gui.drawRect(MARGIN - 3, y - 3, MARGIN + widest + 3, y + spacing * lines.length + 1, PANEL_COLOR);
    for (String line : lines) {
      font.drawStringWithShadow(line, MARGIN, y, 0xFFFFFF);
      y += spacing;
    }
  }
}
