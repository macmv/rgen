package net.macmv.rgen;

import java.io.IOException;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.function.BiConsumer;
import java.util.function.Function;
import net.macmv.rgen.rust.DevSettings;
import net.macmv.rgen.rust.RustGenerator;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiButton;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.GuiTextField;
import net.minecraft.server.integrated.IntegratedServer;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

// The dev-only settings screen. Only opened from the pause menu in non-bundled builds.
public class RGenSettingsScreen extends GuiScreen {
  private static final String NULL = "null";
  private static final String NULL_TEXT = "<no override>";
  private static final int DIM = 0x808080;
  private static final int ROW_HEIGHT = 12;
  private static final int MAX_ROWS = 8;
  private static final int RESET_ID = 100;
  private static final int REGEN_ID = 200;
  private static final int DONE_ID = 201;

  private final GuiScreen parent;
  private final List<Dropdown> dropdowns = new ArrayList<>();
  private Dropdown open = null;

  public RGenSettingsScreen(GuiScreen parent) {
    this.parent = parent;
  }

  @Override
  public void initGui() {
    Keyboard.enableRepeatEvents(true);
    buttonList.clear();
    dropdowns.clear();
    open = null;

    int w = 150;
    int h = 20;
    int x = width / 2 - (w + 4 + h) / 2;
    int y = height / 4;

    dropdowns.add(new Dropdown(0, "Climate type", RustGenerator.climateTypes(), x, y, w, h,
        s -> s.climate_type_override, (s, v) -> s.climate_type_override = v));
    dropdowns.add(new Dropdown(1, "Geographic type", DevSettings.GEOGRAPHIC_TYPES, x, y + 40, w, h,
        s -> s.geographic_type_override, (s, v) -> s.geographic_type_override = v));

    for (Dropdown d : dropdowns) {
      buttonList.add(new ResetButton(RESET_ID + d.id, x + w + 4, d.y, h));
    }

    buttonList.add(new GuiButton(REGEN_ID, width / 2 - 100, height / 4 + 100, 200, 20, "Regenerate World"));
    buttonList.add(new GuiButton(DONE_ID, width / 2 - 100, height / 4 + 124, 200, 20, "Done"));
  }

  @Override
  public void onGuiClosed() {
    // Persist into the world, so the settings come back next time it is opened. This runs for
    // Done, Regenerate (which closes the screen before reloading), and Escape.
    IntegratedServer server = mc.getIntegratedServer();
    if (server != null) {
      RustGenerator.dev_settings.save(server.getWorld(0).getSaveHandler().getWorldDirectory());
    }
    Keyboard.enableRepeatEvents(false);
  }

  @Override
  protected void actionPerformed(GuiButton button) throws IOException {
    if (button.id >= RESET_ID && button.id < REGEN_ID) {
      Dropdown d = dropdowns.get(button.id - RESET_ID);
      d.set(d.applied());
    } else if (button.id == REGEN_ID) {
      // The same thing `=` does.
      IntegratedServer server = mc.getIntegratedServer();
      if (server == null) {
        System.out.println("Not in singleplayer, skipping.");
      } else {
        mc.displayGuiScreen(null);
        server.addScheduledTask(RustGenerator::reload);
      }
    } else if (button.id == DONE_ID) {
      mc.displayGuiScreen(parent);
    }
  }

  @Override
  public void drawScreen(int mouse_x, int mouse_y, float partial_ticks) {
    drawDefaultBackground();
    drawCenteredString(fontRenderer, "RGen Settings", width / 2, height / 4 - 30, 0xFFFFFF);

    // While a dropdown is open, it covers the buttons below it, so they must not see the mouse.
    int bx = open != null && open.list_contains(mouse_x, mouse_y) ? -1 : mouse_x;
    int by = open != null && open.list_contains(mouse_x, mouse_y) ? -1 : mouse_y;
    super.drawScreen(bx, by, partial_ticks);

    for (Dropdown d : dropdowns) {
      d.draw(mouse_x, mouse_y);
    }
    // Draw the open list last, so it is on top of everything.
    if (open != null) {
      open.draw_list(mouse_x, mouse_y);
    }
  }

  @Override
  protected void mouseClicked(int mouse_x, int mouse_y, int mouse_button) throws IOException {
    if (open != null && open.list_contains(mouse_x, mouse_y)) {
      open.click_list(mouse_y);
      return;
    }

    for (Dropdown d : dropdowns) {
      if (d.field.mouseClicked(mouse_x, mouse_y, mouse_button)) {
        if (open != d) {
          if (open != null) open.close();
          open = d;
          d.begin();
        }
        return;
      }
    }

    if (open != null) {
      open.close();
      open = null;
    }
    super.mouseClicked(mouse_x, mouse_y, mouse_button);
  }

  @Override
  protected void keyTyped(char typed_char, int key_code) throws IOException {
    if (open != null) {
      if (key_code == Keyboard.KEY_ESCAPE) {
        open.close();
        open = null;
      } else if (key_code == Keyboard.KEY_RETURN || key_code == Keyboard.KEY_NUMPADENTER) {
        if (!open.matches.isEmpty()) open.set(open.matches.get(0));
        open.close();
        open = null;
      } else {
        open.field.textboxKeyTyped(typed_char, key_code);
        open.refilter();
      }
      return;
    }
    super.keyTyped(typed_char, key_code);
  }

  @Override
  public void handleMouseInput() throws IOException {
    super.handleMouseInput();
    int wheel = Mouse.getEventDWheel();
    if (wheel != 0 && open != null) {
      open.scroll(wheel > 0 ? -1 : 1);
    }
  }

  @Override
  public void updateScreen() {
    for (Dropdown d : dropdowns) {
      d.field.updateCursorCounter();
    }
  }

  @Override
  public boolean doesGuiPauseGame() {
    return false;
  }

  // A square button with a circular arrow on it.
  private static class ResetButton extends GuiButton {
    private static final String[] ICON = {
      "......X....",
      "...XXXXX...",
      "..XX..X....",
      ".XX........",
      ".X.......X.",
      ".X.......X.",
      ".X.......X.",
      ".XX.....XX.",
      "..XX...XX..",
      "...XXXXX...",
    };

    ResetButton(int id, int x, int y, int size) {
      super(id, x, y, size, size, "");
    }

    @Override
    public void drawButton(Minecraft mc, int mouse_x, int mouse_y, float partial_ticks) {
      super.drawButton(mc, mouse_x, mouse_y, partial_ticks);
      if (!visible) return;

      int color = hovered ? 0xFFFFFFA0 : 0xFFE0E0E0;
      int left = x + (width - ICON[0].length()) / 2;
      int top = y + (height - ICON.length) / 2;
      for (int row = 0; row < ICON.length; row++) {
        for (int col = 0; col < ICON[row].length(); col++) {
          if (ICON[row].charAt(col) == 'X') {
            Gui.drawRect(left + col, top + row, left + col + 1, top + row + 1, color);
          }
        }
      }
    }
  }

  // A text box that filters a list of options as you type.
  private class Dropdown {
    final int id;
    final String label;
    final String[] options;
    final int x, y, w, h;
    final Function<DevSettings, String> getter;
    final BiConsumer<DevSettings, String> setter;
    final GuiTextField field;

    List<String> matches = new ArrayList<>();
    int scroll = 0;

    Dropdown(int id, String label, String[] options, int x, int y, int w, int h,
             Function<DevSettings, String> getter, BiConsumer<DevSettings, String> setter) {
      this.id = id;
      this.label = label;
      this.options = options;
      this.x = x;
      this.y = y;
      this.w = w;
      this.h = h;
      this.getter = getter;
      this.setter = setter;
      this.field = new GuiTextField(id, fontRenderer, x, y, w, h);
      this.field.setMaxStringLength(32);
      show_value();
    }

    String value() {
      return getter.apply(RustGenerator.dev_settings);
    }

    String applied() {
      return getter.apply(RustGenerator.applied_dev_settings);
    }

    boolean modified() {
      return !java.util.Objects.equals(value(), applied());
    }

    // The "null" entry clears the override.
    void set(String value) {
      setter.accept(RustGenerator.dev_settings, NULL.equals(value) ? null : value);
      show_value();
    }

    void show_value() {
      String v = value();
      field.setText(v == null ? NULL_TEXT : v);
      field.setFocused(false);
      field.setTextColor(value() == null ? DIM : 0xE0E0E0);
    }

    // Starts searching: the box is emptied, and focused.
    void begin() {
      field.setText("");
      field.setFocused(true);
      refilter();
    }

    void close() {
      show_value();
    }

    void refilter() {
      String q = field.getText().toLowerCase(Locale.ROOT).replace(' ', '_');
      matches = new ArrayList<>();
      if (NULL.contains(q) || "no_override".contains(q)) matches.add(NULL);
      for (String o : options) {
        if (o.contains(q)) matches.add(o);
      }
      scroll = 0;
    }

    void scroll(int delta) {
      int max = Math.max(0, matches.size() - MAX_ROWS);
      scroll = Math.max(0, Math.min(max, scroll + delta));
    }

    int list_height() {
      return Math.max(1, Math.min(MAX_ROWS, matches.size())) * ROW_HEIGHT;
    }

    boolean list_contains(int mx, int my) {
      return mx >= x && mx < x + w && my >= y + h && my < y + h + list_height();
    }

    void click_list(int my) {
      int idx = scroll + (my - (y + h)) / ROW_HEIGHT;
      if (idx >= 0 && idx < matches.size()) {
        set(matches.get(idx));
        open = null;
      }
    }

    void draw(int mx, int my) {
      drawString(fontRenderer, label, x, y - 12, 0xA0A0A0);
      field.drawTextBox();

      // Outline the box in yellow when it differs from what the world was generated with.
      if (modified()) {
        int c = 0xFFFFFF55;
        Gui.drawRect(x - 1, y - 1, x + w + 1, y, c);
        Gui.drawRect(x - 1, y + h, x + w + 1, y + h + 1, c);
        Gui.drawRect(x - 1, y, x, y + h, c);
        Gui.drawRect(x + w, y, x + w + 1, y + h, c);
      }
    }

    void draw_list(int mx, int my) {
      int top = y + h;
      Gui.drawRect(x, top, x + w, top + list_height(), 0xF0000000);

      if (matches.isEmpty()) {
        drawString(fontRenderer, "No matches", x + 4, top + 2, 0x808080);
        return;
      }

      for (int i = 0; i < MAX_ROWS && scroll + i < matches.size(); i++) {
        int row_y = top + i * ROW_HEIGHT;
        boolean hover = list_contains(mx, my) && (my - top) / ROW_HEIGHT == i;
        if (hover) Gui.drawRect(x, row_y, x + w, row_y + ROW_HEIGHT, 0xFF404040);
        String entry = matches.get(scroll + i);
        boolean is_null = NULL.equals(entry);
        drawString(fontRenderer, is_null ? NULL_TEXT : entry, x + 4, row_y + 2, is_null ? (hover ? 0xB0B0B0 : DIM) : hover ? 0xFFFF55 : 0xE0E0E0);
      }
    }
  }
}
