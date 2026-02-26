import threading
import sys
import winreg
from pathlib import Path
from typing import Callable, Optional
import pystray
from PIL import Image

from .i18n import t


class SystemTray:
    REG_KEY = r"Software\Microsoft\Windows\CurrentVersion\Run"
    APP_NAME = "QuickPhrase"
    
    def __init__(self, 
                 on_show: Callable,
                 on_quit: Callable,
                 icon_path: Optional[Path] = None):
        self.on_show = on_show
        self.on_quit = on_quit
        self.icon_path = icon_path
        self._icon: Optional[pystray.Icon] = None
        self._running = False
        self._autostart_enabled = self._check_autostart()
    
    def _check_autostart(self) -> bool:
        try:
            key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, self.REG_KEY, 0, winreg.KEY_READ)
            winreg.QueryValueEx(key, self.APP_NAME)
            winreg.CloseKey(key)
            return True
        except WindowsError:
            return False
    
    def _set_autostart(self, enabled: bool) -> None:
        try:
            key = winreg.OpenKey(winreg.HKEY_CURRENT_USER, self.REG_KEY, 0, winreg.KEY_WRITE)
            if enabled:
                if getattr(sys, 'frozen', False):
                    exe_path = sys.executable
                else:
                    exe_path = str(Path(__file__).parent.parent.parent.parent / "dist" / "快捷短语.exe")
                winreg.SetValueEx(key, self.APP_NAME, 0, winreg.REG_SZ, f'"{exe_path}"')
            else:
                try:
                    winreg.DeleteValue(key, self.APP_NAME)
                except WindowsError:
                    pass
            winreg.CloseKey(key)
            self._autostart_enabled = enabled
        except WindowsError:
            pass
    
    def _create_icon_image(self) -> Image.Image:
        if self.icon_path and self.icon_path.exists():
            return Image.open(self.icon_path)
        
        img = Image.new('RGBA', (64, 64), color=(0, 0, 0, 0))
        from PIL import ImageDraw
        draw = ImageDraw.Draw(img)
        
        padding = 8
        corner_radius = 8
        bg_color = (0, 120, 212)
        draw.rounded_rectangle(
            [padding, padding, 64 - padding, 64 - padding],
            radius=corner_radius,
            fill=bg_color
        )
        
        return img
    
    def _create_menu(self) -> pystray.Menu:
        return pystray.Menu(
            pystray.MenuItem(t('tray_show'), self._on_show_clicked, default=True),
            pystray.Menu.SEPARATOR,
            pystray.MenuItem(t('menu_autostart'), self._toggle_autostart, checked=lambda item: self._autostart_enabled),
            pystray.Menu.SEPARATOR,
            pystray.MenuItem(t('tray_quit'), self._on_quit_clicked),
        )
    
    def _toggle_autostart(self, icon, item) -> None:
        self._set_autostart(not self._autostart_enabled)
        icon.menu = self._create_menu()
    
    def _on_show_clicked(self, icon, item) -> None:
        self.on_show()
    
    def _on_quit_clicked(self, icon, item) -> None:
        self.stop()
        self.on_quit()
    
    def start(self) -> None:
        if self._running:
            return
        
        self._running = True
        
        image = self._create_icon_image()
        menu = self._create_menu()
        
        self._icon = pystray.Icon(
            "quick_phrase",
            image,
            "快捷短语",
            menu
        )
        
        thread = threading.Thread(target=self._icon.run, daemon=True)
        thread.start()
    
    def stop(self) -> None:
        if self._icon:
            self._icon.stop()
            self._running = False
    
    def update_tooltip(self, text: str) -> None:
        if self._icon:
            self._icon.title = text
