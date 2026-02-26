import threading
from typing import Callable, Optional
from pynput import keyboard


class HotkeyManager:
    def __init__(self):
        self._listener: Optional[keyboard.GlobalHotKeys] = None
        self._current_hotkey: Optional[str] = None
        self._callback: Optional[Callable] = None
        self._lock = threading.Lock()
    
    def parse_hotkey(self, hotkey_str: str) -> dict:
        keys = hotkey_str.lower().replace(" ", "").split("+")
        return set(keys)
    
    def _get_pynput_hotkey(self, hotkey_str: str) -> str:
        key_map = {
            "ctrl": "<ctrl>",
            "alt": "<alt>",
            "shift": "<shift>",
            "cmd": "<cmd>",
            "win": "<cmd>",
        }
        
        parts = hotkey_str.lower().replace(" ", "").split("+")
        result = []
        
        for part in parts:
            if part in key_map:
                result.append(key_map[part])
            elif len(part) == 1:
                result.append(part)
            else:
                result.append(f"<{part}>")
        
        return "+".join(result)
    
    def register(self, hotkey_str: str, callback: Callable) -> bool:
        with self._lock:
            self._stop_listener()
            
            self._current_hotkey = hotkey_str
            self._callback = callback
            
            try:
                pynput_hotkey = self._get_pynput_hotkey(hotkey_str)
                
                self._listener = keyboard.GlobalHotKeys({
                    pynput_hotkey: callback
                })
                self._listener.start()
                return True
            except Exception:
                return False
    
    def _stop_listener(self) -> None:
        if self._listener is not None:
            try:
                self._listener.stop()
            except Exception:
                pass
            self._listener = None
    
    def stop(self) -> None:
        with self._lock:
            self._stop_listener()
            self._current_hotkey = None
            self._callback = None
    
    def update_hotkey(self, hotkey_str: str) -> bool:
        if self._callback is not None:
            return self.register(hotkey_str, self._callback)
        return False
