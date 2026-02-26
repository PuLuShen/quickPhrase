from dataclasses import dataclass, field
from pathlib import Path
from typing import List, Dict, Optional
import json
import uuid


@dataclass
class PhraseItem:
    id: str
    name: str
    content: str
    category_id: str = ""
    hidden: bool = False
    
    def to_dict(self) -> dict:
        return {
            "id": self.id,
            "name": self.name,
            "content": self.content,
            "category_id": self.category_id,
            "hidden": self.hidden
        }
    
    @classmethod
    def from_dict(cls, data: dict) -> "PhraseItem":
        return cls(
            id=data.get("id", str(uuid.uuid4())),
            name=data.get("name", ""),
            content=data.get("content", ""),
            category_id=data.get("category_id", ""),
            hidden=data.get("hidden", False)
        )


@dataclass
class Category:
    id: str
    name: str
    
    def to_dict(self) -> dict:
        return {
            "id": self.id,
            "name": self.name
        }
    
    @classmethod
    def from_dict(cls, data: dict) -> "Category":
        return cls(
            id=data.get("id", str(uuid.uuid4())),
            name=data.get("name", "")
        )


@dataclass
class Theme:
    name: str
    bg_color: str
    fg_color: str
    button_bg: str
    button_fg: str
    accent_color: str
    list_bg: str
    list_fg: str
    select_bg: str
    select_fg: str
    border_color: str = "#e2e8f0"
    hover_color: str = "#f1f5f9"


PRESET_THEMES = {
    "default": Theme(
        name="默认",
        bg_color="#ffffff",
        fg_color="#1f2937",
        button_bg="#f3f4f6",
        button_fg="#4b5563",
        accent_color="#3b82f6",
        list_bg="#ffffff",
        list_fg="#374151",
        select_bg="#dbeafe",
        select_fg="#1d4ed8",
        border_color="#e5e7eb",
        hover_color="#f9fafb"
    ),
    "dark": Theme(
        name="深色",
        bg_color="#111827",
        fg_color="#f9fafb",
        button_bg="#1f2937",
        button_fg="#d1d5db",
        accent_color="#60a5fa",
        list_bg="#1f2937",
        list_fg="#e5e7eb",
        select_bg="#1e40af",
        select_fg="#ffffff",
        border_color="#374151",
        hover_color="#374151"
    ),
    "ocean": Theme(
        name="海洋",
        bg_color="#f0fdfa",
        fg_color="#0f766e",
        button_bg="#ccfbf1",
        button_fg="#065f46",
        accent_color="#06b6d4",
        list_bg="#ffffff",
        list_fg="#0d9488",
        select_bg="#a7f3d0",
        select_fg="#047857",
        border_color="#99f6e4",
        hover_color="#f0fdf4"
    ),
    "forest": Theme(
        name="森林",
        bg_color="#f0fdf4",
        fg_color="#166534",
        button_bg="#dcfce7",
        button_fg="#15803d",
        accent_color="#22c55e",
        list_bg="#ffffff",
        list_fg="#166534",
        select_bg="#bbf7d0",
        select_fg="#15803d",
        border_color="#86efac",
        hover_color="#dcfce7"
    ),
    "sunset": Theme(
        name="日落",
        bg_color="#fff7ed",
        fg_color="#9a3412",
        button_bg="#ffedd5",
        button_fg="#c2410c",
        accent_color="#f97316",
        list_bg="#ffffff",
        list_fg="#9a3412",
        select_bg="#fed7aa",
        select_fg="#c2410c",
        border_color="#fdba74",
        hover_color="#ffedd5"
    ),
    "lavender": Theme(
        name="薰衣草",
        bg_color="#faf5ff",
        fg_color="#6b21a8",
        button_bg="#f3e8ff",
        button_fg="#7e22ce",
        accent_color="#a855f7",
        list_bg="#ffffff",
        list_fg="#6b21a8",
        select_bg="#e9d5ff",
        select_fg="#6b21a8",
        border_color="#d8b4fe",
        hover_color="#f3e8ff"
    ),
    "rose": Theme(
        name="玫瑰",
        bg_color="#fff1f2",
        fg_color="#9f1239",
        button_bg="#ffe4e6",
        button_fg="#be185d",
        accent_color="#f43f5e",
        list_bg="#ffffff",
        list_fg="#9f1239",
        select_bg="#fecdd3",
        select_fg="#be185d",
        border_color="#fda4af",
        hover_color="#ffe4e6"
    ),
    "monochrome": Theme(
        name="单色",
        bg_color="#f8fafc",
        fg_color="#334155",
        button_bg="#e2e8f0",
        button_fg="#64748b",
        accent_color="#94a3b8",
        list_bg="#ffffff",
        list_fg="#475569",
        select_bg="#e2e8f0",
        select_fg="#475569",
        border_color="#cbd5e1",
        hover_color="#f1f5f9"
    ),
    "chinese": Theme(
        name="国风",
        bg_color="#f8f4e9",  # 宣纸色
        fg_color="#3d2314",  # 墨色
        button_bg="#e8d4c0",  # 淡茶色
        button_fg="#8c4c31",  # 棕红色
        accent_color="#c8102e",  # 朱砂红
        list_bg="#ffffff",  # 白色
        list_fg="#5d3a21",  # 深棕色
        select_bg="#d4a76a",  # 古铜色
        select_fg="#ffffff",  # 白色
        border_color="#d4a76a",  # 古铜色
        hover_color="#f0e6d2"  # 浅米色
    ),
}


@dataclass
class Config:
    phrases: List[PhraseItem] = field(default_factory=list)
    categories: List[Category] = field(default_factory=list)
    hotkey: str = "alt+shift"
    theme_name: str = "chinese"
    keep_window_open: bool = False
    language: str = "zh_CN"
    config_path: Optional[str] = None
    # 密码生成器设置
    password_length: int = 16
    password_uppercase: bool = True
    password_lowercase: bool = True
    password_digits: bool = True
    password_symbols: bool = True
    
    def to_dict(self) -> dict:
        return {
            "phrases": [p.to_dict() for p in self.phrases],
            "categories": [c.to_dict() for c in self.categories],
            "hotkey": self.hotkey,
            "theme_name": self.theme_name,
            "keep_window_open": self.keep_window_open,
            "language": self.language,
            "config_path": self.config_path,
            "password_length": self.password_length,
            "password_uppercase": self.password_uppercase,
            "password_lowercase": self.password_lowercase,
            "password_digits": self.password_digits,
            "password_symbols": self.password_symbols
        }
    
    @classmethod
    def from_dict(cls, data: dict) -> "Config":
        return cls(
            phrases=[PhraseItem.from_dict(p) for p in data.get("phrases", [])],
            categories=[Category.from_dict(c) for c in data.get("categories", [])],
            hotkey=data.get("hotkey", "alt+shift"),
            theme_name=data.get("theme_name", "default"),
            keep_window_open=data.get("keep_window_open", False),
            language=data.get("language", "zh_CN"),
            config_path=data.get("config_path"),
            password_length=data.get("password_length", 16),
            password_uppercase=data.get("password_uppercase", True),
            password_lowercase=data.get("password_lowercase", True),
            password_digits=data.get("password_digits", True),
            password_symbols=data.get("password_symbols", True)
        )


class ConfigManager:
    DEFAULT_PHRASES = [
        ("示例短语", "这是一个示例短语内容"),
        ("当前时间", "{{datetime}}"),
        ("当前日期", "{{date}}"),
    ]
    
    def __init__(self, config_path: Optional[Path] = None):
        self.config_path = config_path or self._get_default_config_path()
        self.config = self._load_config()
        self._init_default_phrases()
    
    def _get_default_config_path(self) -> Path:
        if sys.platform == "win32":
            config_dir = Path.home() / "AppData" / "Local" / "QuickPhrase"
        else:
            config_dir = Path.home() / ".config" / "quickphrase"
        config_dir.mkdir(parents=True, exist_ok=True)
        return config_dir / "config.json"
    
    def _load_config(self) -> Config:
        if self.config_path.exists():
            try:
                with open(self.config_path, "r", encoding="utf-8") as f:
                    data = json.load(f)
                return Config.from_dict(data)
            except Exception:
                pass
        return Config()
    
    def save(self) -> None:
        try:
            with open(self.config_path, "w", encoding="utf-8") as f:
                json.dump(self.config.to_dict(), f, ensure_ascii=False, indent=2)
        except Exception as e:
            print(f"保存配置失败: {e}")
    
    def _init_default_phrases(self) -> None:
        if not self.config.phrases:
            for name, content in self.DEFAULT_PHRASES:
                self.add_phrase(name, content)
    
    def add_phrase(self, name: str, content: str, category_id: str = "", hidden: bool = False) -> PhraseItem:
        phrase = PhraseItem(
            id=str(uuid.uuid4()),
            name=name,
            content=content,
            category_id=category_id,
            hidden=hidden
        )
        self.config.phrases.append(phrase)
        self.save()
        return phrase
    
    def delete_phrase(self, phrase_id: str) -> bool:
        for i, phrase in enumerate(self.config.phrases):
            if phrase.id == phrase_id:
                self.config.phrases.pop(i)
                self.save()
                return True
        return False
    
    def update_phrase(self, phrase_id: str, **kwargs) -> bool:
        for phrase in self.config.phrases:
            if phrase.id == phrase_id:
                for key, value in kwargs.items():
                    if hasattr(phrase, key):
                        setattr(phrase, key, value)
                self.save()
                return True
        return False
    
    def add_category(self, name: str) -> Category:
        category = Category(
            id=str(uuid.uuid4()),
            name=name
        )
        self.config.categories.append(category)
        self.save()
        return category
    
    def delete_category(self, category_id: str) -> bool:
        for i, category in enumerate(self.config.categories):
            if category.id == category_id:
                self.config.categories.pop(i)
                for phrase in self.config.phrases:
                    if phrase.category_id == category_id:
                        phrase.category_id = ""
                self.save()
                return True
        return False
    
    def update_category(self, category_id: str, name: str) -> bool:
        for category in self.config.categories:
            if category.id == category_id:
                category.name = name
                self.save()
                return True
        return False
    
    def get_phrases_by_category(self, category_id: str) -> List[PhraseItem]:
        return [p for p in self.config.phrases if p.category_id == category_id]
    
    def get_category_by_id(self, category_id: str) -> Optional[Category]:
        for category in self.config.categories:
            if category.id == category_id:
                return category
        return None
    
    def get_theme(self) -> Theme:
        return PRESET_THEMES.get(self.config.theme_name, PRESET_THEMES["default"])
    
    def set_theme(self, theme_name: str) -> None:
        if theme_name in PRESET_THEMES:
            self.config.theme_name = theme_name
            self.save()
    
    def set_hotkey(self, hotkey: str) -> None:
        self.config.hotkey = hotkey
        self.save()
    
    def set_config_path(self, path: Optional[str]) -> None:
        self.config.config_path = path
        self.save()
    
    def set_keep_window_open(self, keep_open: bool) -> None:
        self.config.keep_window_open = keep_open
        self.save()
    
    def set_language(self, language: str) -> None:
        self.config.language = language
        self.save()


import sys