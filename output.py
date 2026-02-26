import time
import pyperclip
from pynput.keyboard import Controller, Key


class TextOutput:
    def __init__(self):
        self.keyboard = Controller()
    
    def type_text(self, text: str, use_clipboard: bool = True) -> None:
        if use_clipboard:
            self._type_via_clipboard(text)
        else:
            self._type_directly(text)
    
    def _type_via_clipboard(self, text: str) -> None:
        original_clipboard = ""
        try:
            original_clipboard = pyperclip.paste()
        except Exception:
            pass
        
        pyperclip.copy(text)
        time.sleep(0.05)
        
        with self.keyboard.pressed(Key.ctrl):
            self.keyboard.press("v")
            self.keyboard.release("v")
        
        time.sleep(0.05)
        
        try:
            pyperclip.copy(original_clipboard)
        except Exception:
            pass
    
    def _type_directly(self, text: str) -> None:
        for char in text:
            self.keyboard.type(char)
