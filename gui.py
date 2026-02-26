import ctypes
import sys

# 设置DPI感知，必须在导入tkinter之前
if sys.platform == "win32":
    try:
        ctypes.windll.shcore.SetProcessDpiAwareness(2)  # PROCESS_PER_MONITOR_DPI_AWARE
    except:
        try:
            ctypes.windll.user32.SetProcessDPIAware()
        except:
            pass

import tkinter as tk
from tkinter import ttk, messagebox, simpledialog, filedialog
from typing import Callable, Optional

from .config import ConfigManager, PhraseItem, Category, Theme, PRESET_THEMES
from .i18n import t, set_language, get_available_languages, get_language_name
from .output import TextOutput
from .hotkey import HotkeyManager
from .tray import SystemTray
from .single_instance import SingleInstance


class DPIScaler:
    """DPI缩放辅助类，用于根据系统DPI自动调整间距和大小"""
    def __init__(self, window):
        self.window = window
        self._base_dpi = 96  # Windows默认DPI
        self._scale_factor = self._get_scale_factor()
        self._apply_scaling()
    
    def _get_scale_factor(self) -> float:
        """获取DPI缩放因子"""
        try:
            # 获取窗口DPI
            hwnd = ctypes.windll.user32.GetParent(self.window.winfo_id())
            if hwnd == 0:
                hwnd = self.window.winfo_id()
            dpi = ctypes.windll.user32.GetDpiForWindow(hwnd)
            return dpi / self._base_dpi
        except:
            # 如果获取失败，使用tkinter的缩放
            try:
                return self.window.tk.call('tk', 'scaling')
            except:
                return 1.0
    
    def _apply_scaling(self):
        """应用全局缩放"""
        try:
            # 设置tkinter的全局缩放因子
            self.window.tk.call('tk', 'scaling', self._scale_factor)
        except:
            pass
    
    def scale(self, value: int) -> int:
        """缩放整数值"""
        return max(1, int(value * self._scale_factor))
    
    def scale_font_size(self, size: int) -> int:
        """缩放字体大小"""
        return max(8, int(size * self._scale_factor))


class NoFocusWindow(tk.Tk):
    def __init__(self):
        super().__init__()
        self._setup_no_focus()
    
    def _setup_no_focus(self) -> None:
        if sys.platform == "win32":
            GWL_EXSTYLE = -20
            WS_EX_NOACTIVATE = 0x08000000
            WS_EX_APPWINDOW = 0x00040000
            
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id())
            style = ctypes.windll.user32.GetWindowLongW(hwnd, GWL_EXSTYLE)
            style = style | WS_EX_NOACTIVATE
            ctypes.windll.user32.SetWindowLongW(hwnd, GWL_EXSTYLE, style)
    
    def deiconify(self) -> None:
        super().deiconify()
        if sys.platform == "win32":
            HWND_TOPMOST = -1
            SWP_NOACTIVATE = 0x0010
            SWP_NOMOVE = 0x0002
            SWP_NOSIZE = 0x0001
            
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id())
            ctypes.windll.user32.SetWindowPos(
                hwnd, HWND_TOPMOST, 0, 0, 0, 0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE
            )


class PhraseDialog(tk.Toplevel):
    def __init__(self, parent, title: str, config_manager: ConfigManager, phrase: Optional[PhraseItem] = None,
                 initial_name: str = "", initial_content: str = ""):
        super().__init__(parent)
        self.title(title)
        self.result: Optional[tuple[str, str, str, bool]] = None
        self.phrase = phrase
        self.config_manager = config_manager
        self.initial_name = initial_name
        self.initial_content = initial_content
        
        self.geometry("600x1")
        self.resizable(False, False)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        theme = self.config_manager.get_theme()
        self.configure(bg=theme.bg_color)
        
        frame = tk.Frame(self, bg=theme.bg_color, padx=20, pady=20)
        frame.pack(fill=tk.BOTH, expand=True)
        frame.grid_rowconfigure(1, weight=1)
        frame.grid_columnconfigure(1, weight=1)
        
        tk.Label(frame, text=t('label_name'), bg=theme.bg_color, fg=theme.fg_color,
                font=("Microsoft YaHei UI", 12)).grid(row=0, column=0, sticky=tk.W, pady=8)
        self.name_entry = tk.Entry(frame, width=45, bg=theme.list_bg, fg=theme.list_fg,
                                   font=("Microsoft YaHei UI", 12), relief="solid", bd=1)
        self.name_entry.grid(row=0, column=1, pady=8, padx=(10, 0))
        
        tk.Label(frame, text=t('label_content'), bg=theme.bg_color, fg=theme.fg_color,
                font=("Microsoft YaHei UI", 12)).grid(row=1, column=0, sticky=tk.NW, pady=8)
        
        content_frame = tk.Frame(frame, bg=theme.list_bg, bd=1, relief="solid")
        content_frame.grid(row=1, column=1, pady=8, padx=(10, 0), sticky="nsew")
        
        self.content_text = tk.Text(content_frame, width=45, height=5, 
                                    bg=theme.list_bg, fg=theme.list_fg,
                                    font=("Microsoft YaHei UI", 12), relief="flat",
                                    wrap=tk.WORD, padx=8, pady=8)
        self.content_text.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)
        
        content_scroll = tk.Scrollbar(content_frame, orient=tk.VERTICAL, 
                                      command=self.content_text.yview,
                                      bg=theme.button_bg)
        content_scroll.pack(side=tk.RIGHT, fill=tk.Y)
        self.content_text.configure(yscrollcommand=content_scroll.set)
        
        tk.Label(frame, text=t('label_category'), bg=theme.bg_color, fg=theme.fg_color,
                font=("Microsoft YaHei UI", 12)).grid(row=2, column=0, sticky=tk.W, pady=8)
        self.category_var = tk.StringVar()
        self.category_combo = ttk.Combobox(frame, textvariable=self.category_var, width=42, state="readonly")
        self.category_combo.grid(row=2, column=1, pady=8, padx=(10, 0))
        
        categories = [t('no_category')] + [c.name for c in self.config_manager.config.categories]
        self.category_combo["values"] = categories
        
        self.hidden_var = tk.BooleanVar(value=False)
        tk.Checkbutton(frame, text=t('label_hidden'), variable=self.hidden_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=("Microsoft YaHei UI", 11), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).grid(row=3, column=0, columnspan=2, sticky=tk.W, pady=8)
        
        if self.phrase:
            self.name_entry.insert(0, self.phrase.name)
            self.content_text.insert("1.0", self.phrase.content)
            if self.phrase.category_id:
                cat = self.config_manager.get_category_by_id(self.phrase.category_id)
                if cat:
                    self.category_var.set(cat.name)
                else:
                    self.category_var.set(t('no_category'))
            else:
                self.category_var.set(t('no_category'))
            self.hidden_var.set(self.phrase.hidden)
        else:
            self.category_var.set(t('no_category'))
            # 填充初始内容
            if self.initial_name:
                self.name_entry.insert(0, self.initial_name)
            if self.initial_content:
                self.content_text.insert("1.0", self.initial_content)
        
        btn_frame = tk.Frame(frame, bg=theme.bg_color)
        btn_frame.grid(row=4, column=0, columnspan=2, pady=20)
        
        tk.Button(btn_frame, text=t('btn_ok'), command=self._on_ok, width=12,
                 bg=theme.accent_color, fg="white", relief="flat",
                 font=("Microsoft YaHei UI", 11), cursor="hand2").pack(side=tk.LEFT, padx=8)
        tk.Button(btn_frame, text=t('btn_cancel'), command=self._on_cancel, width=12,
                 bg=theme.button_bg, fg=theme.button_fg, relief="flat",
                 font=("Microsoft YaHei UI", 11), cursor="hand2").pack(side=tk.LEFT, padx=8)
        
        self.name_entry.focus_set()
    
    def _on_ok(self) -> None:
        name = self.name_entry.get().strip()
        content = self.content_text.get("1.0", tk.END).strip()
        category_name = self.category_var.get()
        hidden = self.hidden_var.get()
        
        if not name:
            messagebox.showwarning(t('warning'), t('warning_input_name'), parent=self)
            return
        if not content:
            messagebox.showwarning(t('warning'), t('warning_input_content_empty'), parent=self)
            return
        
        category_id = ""
        no_category_text = t('no_category')
        if category_name != no_category_text:
            for cat in self.config_manager.config.categories:
                if cat.name == category_name:
                    category_id = cat.id
                    break
        
        self.result = (name, content, category_id, hidden)
        self.destroy()
    
    def _on_cancel(self) -> None:
        self.destroy()


class BatchAddDialog(tk.Toplevel):
    def __init__(self, parent, config_manager: ConfigManager):
        super().__init__(parent)
        self.title(t('dialog_batch_add'))
        self.result: list[tuple[str, str, str, bool]] = []
        self.config_manager = config_manager
        
        self.geometry("680x1")
        self.resizable(True, True)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        theme = self.config_manager.get_theme()
        self.configure(bg=theme.bg_color)
        
        frame = tk.Frame(self, bg=theme.bg_color, padx=20, pady=20)
        frame.pack(fill=tk.BOTH, expand=True)
        
        # 标题
        tk.Label(frame, text=t('dialog_batch_add'), bg=theme.bg_color, fg=theme.accent_color,
                font=('Microsoft YaHei UI', 14, 'bold')).pack(anchor=tk.W)
        
        # 说明区域
        hint_frame = tk.Frame(frame, bg=theme.bg_color)
        hint_frame.pack(fill=tk.X, pady=(10, 15))
        
        tk.Label(hint_frame, text=t('hint_batch_format'), bg=theme.bg_color,
                fg=theme.fg_color, font=('Microsoft YaHei UI', 10)).pack(anchor=tk.W)
        tk.Label(hint_frame, text=t('hint_batch_example'), bg=theme.bg_color,
                fg=theme.button_fg, font=('Microsoft YaHei UI', 10)).pack(anchor=tk.W, pady=(3, 0))
        
        # 文本框区域
        text_frame = tk.Frame(frame, bg=theme.list_bg, bd=1, relief="solid",
                             highlightbackground=theme.border_color, highlightthickness=1)
        text_frame.pack(fill=tk.BOTH, expand=True)
        
        self.text = tk.Text(text_frame, width=70, height=14, 
                           bg=theme.list_bg, fg=theme.list_fg,
                           font=("Consolas", 11), relief="flat",
                           insertbackground=theme.list_fg,
                           selectbackground=theme.select_bg,
                           selectforeground=theme.select_fg,
                           padx=12, pady=12, wrap=tk.NONE)
        
        text_scrollbar_y = tk.Scrollbar(text_frame, orient=tk.VERTICAL, 
                                        command=self.text.yview,
                                        bg=theme.button_bg)
        text_scrollbar_x = tk.Scrollbar(text_frame, orient=tk.HORIZONTAL, 
                                        command=self.text.xview,
                                        bg=theme.button_bg)
        self.text.configure(yscrollcommand=text_scrollbar_y.set, 
                           xscrollcommand=text_scrollbar_x.set)
        
        self.text.grid(row=0, column=0, sticky="nsew")
        text_scrollbar_y.grid(row=0, column=1, sticky="ns")
        text_scrollbar_x.grid(row=1, column=0, sticky="ew")
        
        text_frame.grid_rowconfigure(0, weight=1)
        text_frame.grid_columnconfigure(0, weight=1)
        
        # 快捷操作按钮行
        quick_frame = tk.Frame(frame, bg=theme.bg_color)
        quick_frame.pack(fill=tk.X, pady=(15, 10))
        
        tk.Button(quick_frame, text="📋 从剪贴板导入", command=self._import_clipboard,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 10), relief="flat", padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        tk.Button(quick_frame, text="📝 插入示例", command=self._insert_example,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 10), relief="flat", padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        tk.Button(quick_frame, text="🗑️ 清空", command=self._clear_text,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 10), relief="flat", padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        
        # 选项区域
        opt_frame = tk.Frame(frame, bg=theme.bg_color)
        opt_frame.pack(fill=tk.X, pady=10)
        
        # 分类选择
        tk.Label(opt_frame, text="添加到分类:", bg=theme.bg_color, fg=theme.fg_color,
                font=('Microsoft YaHei UI', 10)).pack(side=tk.LEFT)
        
        self.category_var = tk.StringVar(value=t('no_category'))
        self.category_combo = ttk.Combobox(opt_frame, textvariable=self.category_var, 
                                           width=28, state="readonly")
        self.category_combo.pack(side=tk.LEFT, padx=10)
        
        categories = [t('no_category')] + [c.name for c in self.config_manager.config.categories]
        self.category_combo["values"] = categories
        
        # 隐藏选项
        self.hidden_var = tk.BooleanVar(value=False)
        tk.Checkbutton(opt_frame, text=t('label_hidden'), 
                      variable=self.hidden_var, bg=theme.bg_color, fg=theme.fg_color,
                      font=("Microsoft YaHei UI", 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=15)
        
        # 底部按钮
        btn_frame = tk.Frame(frame, bg=theme.bg_color)
        btn_frame.pack(fill=tk.X, pady=(20, 0))
        
        tk.Button(btn_frame, text="✓ 确定", command=self._on_ok,
                 bg=theme.accent_color, fg="white",
                 font=('Microsoft YaHei UI', 11), relief="flat", padx=30, pady=10, cursor="hand2").pack(side=tk.LEFT, padx=10)
        tk.Button(btn_frame, text="取消", command=self._on_cancel,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 11), relief="flat", padx=30, pady=10, cursor="hand2").pack(side=tk.LEFT, padx=10)
        
        self.text.focus_set()
    
    def _import_clipboard(self) -> None:
        try:
            text = self.clipboard_get()
            current = self.text.get("1.0", tk.END).strip()
            if current:
                self.text.insert(tk.END, "\n" + text)
            else:
                self.text.insert("1.0", text)
        except:
            pass
    
    def _insert_example(self) -> None:
        examples = """邮箱=example@email.com
手机=13800138000
地址=北京市朝阳区xxx路xxx号
签名=祝好，张三"""
        current = self.text.get("1.0", tk.END).strip()
        if current:
            self.text.insert(tk.END, "\n" + examples)
        else:
            self.text.insert("1.0", examples)
    
    def _clear_text(self) -> None:
        self.text.delete("1.0", tk.END)
    
    def _on_ok(self) -> None:
        text = self.text.get("1.0", tk.END).strip()
        if not text:
            messagebox.showwarning(t('warning'), t('warning_input_content'), parent=self)
            return
        
        lines = [line.strip() for line in text.split("\n") if line.strip()]
        parsed: list[tuple[str, str, str, bool]] = []
        
        category_name = self.category_var.get()
        category_id = ""
        no_category_text = t('no_category')
        if category_name != no_category_text:
            for cat in self.config_manager.config.categories:
                if cat.name == category_name:
                    category_id = cat.id
                    break
        
        for i, line in enumerate(lines, 1):
            if "=" not in line:
                messagebox.showwarning(t('warning'), t('warning_format_error', i), parent=self)
                return
            
            parts = line.split("=", 1)
            name = parts[0].strip()
            content = parts[1].strip()
            
            if not name:
                messagebox.showwarning(t('warning'), t('warning_line_name_empty', i), parent=self)
                return
            if not content:
                messagebox.showwarning(t('warning'), t('warning_line_content_empty', i), parent=self)
                return
            
            parsed.append((name, content, category_id, self.hidden_var.get()))
        
        self.result = parsed
        self.destroy()
    
    def _on_cancel(self) -> None:
        self.destroy()


class BatchEditDialog(tk.Toplevel):
    def __init__(self, parent, config_manager: ConfigManager):
        super().__init__(parent)
        self.title(t('dialog_batch_edit'))
        self.config_manager = config_manager
        self.result = False
        
        self.geometry("720x1")
        self.resizable(True, True)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        self._load_phrases()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        theme = self.config_manager.get_theme()
        self.configure(bg=theme.bg_color)
        
        frame = tk.Frame(self, bg=theme.bg_color, padx=20, pady=20)
        frame.pack(fill=tk.BOTH, expand=True)
        
        # 标题
        tk.Label(frame, text=t('dialog_batch_edit'), bg=theme.bg_color, fg=theme.accent_color,
                font=('Microsoft YaHei UI', 14, 'bold')).pack(anchor=tk.W)
        
        # 说明区域
        hint_frame = tk.Frame(frame, bg=theme.bg_color)
        hint_frame.pack(fill=tk.X, pady=(10, 15))
        
        tk.Label(hint_frame, text=t('hint_batch_format'), bg=theme.bg_color,
                fg=theme.fg_color, font=('Microsoft YaHei UI', 10)).pack(anchor=tk.W)
        tk.Label(hint_frame, text=t('hint_batch_edit'), bg=theme.bg_color,
                fg=theme.button_fg, font=('Microsoft YaHei UI', 10)).pack(anchor=tk.W, pady=(3, 0))
        
        # 文本框区域
        text_frame = tk.Frame(frame, bg=theme.list_bg, bd=1, relief="solid",
                             highlightbackground=theme.border_color, highlightthickness=1)
        text_frame.pack(fill=tk.BOTH, expand=True)
        
        self.text = tk.Text(text_frame, width=70, height=16, 
                           bg=theme.list_bg, fg=theme.list_fg,
                           font=("Consolas", 11), relief="flat",
                           insertbackground=theme.list_fg,
                           selectbackground=theme.select_bg,
                           selectforeground=theme.select_fg,
                           padx=12, pady=12, wrap=tk.NONE)
        
        text_scrollbar_y = tk.Scrollbar(text_frame, orient=tk.VERTICAL, 
                                        command=self.text.yview, bg=theme.button_bg)
        text_scrollbar_x = tk.Scrollbar(text_frame, orient=tk.HORIZONTAL, 
                                        command=self.text.xview, bg=theme.button_bg)
        self.text.configure(yscrollcommand=text_scrollbar_y.set, 
                           xscrollcommand=text_scrollbar_x.set)
        
        self.text.grid(row=0, column=0, sticky="nsew")
        text_scrollbar_y.grid(row=0, column=1, sticky="ns")
        text_scrollbar_x.grid(row=1, column=0, sticky="ew")
        
        text_frame.grid_rowconfigure(0, weight=1)
        text_frame.grid_columnconfigure(0, weight=1)
        
        # 快捷操作按钮行
        quick_frame = tk.Frame(frame, bg=theme.bg_color)
        quick_frame.pack(fill=tk.X, pady=(15, 10))
        
        tk.Button(quick_frame, text="📋 从剪贴板导入", command=self._import_from_clipboard,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 10), relief="flat", padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        tk.Button(quick_frame, text="📋 导出到剪贴板", command=self._export_to_clipboard,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 10), relief="flat", padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        
        # 选项区域
        opt_frame = tk.Frame(frame, bg=theme.bg_color)
        opt_frame.pack(fill=tk.X, pady=10)
        
        # 分类筛选
        tk.Label(opt_frame, text="筛选分类:", bg=theme.bg_color, fg=theme.fg_color,
                font=('Microsoft YaHei UI', 10)).pack(side=tk.LEFT)
        
        self.category_var = tk.StringVar(value="全部")
        self.category_combo = ttk.Combobox(opt_frame, textvariable=self.category_var, 
                                           width=25, state="readonly")
        self.category_combo.pack(side=tk.LEFT, padx=10)
        self.category_combo.bind("<<ComboboxSelected>>", self._on_category_change)
        
        # 隐藏选项
        self.hidden_var = tk.BooleanVar(value=False)
        tk.Checkbutton(opt_frame, text="新增内容隐藏", variable=self.hidden_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=('Microsoft YaHei UI', 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=15)
        
        self._update_categories()
        
        # 底部按钮
        btn_frame = tk.Frame(frame, bg=theme.bg_color)
        btn_frame.pack(fill=tk.X, pady=(20, 0))
        
        tk.Button(btn_frame, text="✓ 保存", command=self._on_save,
                 bg=theme.accent_color, fg="white",
                 font=('Microsoft YaHei UI', 11), relief="flat", padx=30, pady=10, cursor="hand2").pack(side=tk.LEFT, padx=10)
        tk.Button(btn_frame, text="取消", command=self._on_cancel,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=('Microsoft YaHei UI', 11), relief="flat", padx=30, pady=10, cursor="hand2").pack(side=tk.LEFT, padx=10)
    
    def _update_categories(self) -> None:
        categories = [t('all'), t('no_category')] + [c.name for c in self.config_manager.config.categories]
        self.category_combo["values"] = categories
    
    def _get_category_id(self, name: str) -> str:
        all_text = t('all')
        no_category_text = t('no_category')
        if name in (all_text, no_category_text):
            return ""
        for cat in self.config_manager.config.categories:
            if cat.name == name:
                return cat.id
        return ""
    
    def _load_phrases(self) -> None:
        self.text.delete("1.0", tk.END)
        
        category_name = self.category_var.get()
        show_all = category_name == "全部"
        category_id = self._get_category_id(category_name) if not show_all else None
        
        for phrase in self.config_manager.config.phrases:
            if show_all or phrase.category_id == category_id:
                line = f"{phrase.name}={phrase.content}\n"
                self.text.insert(tk.END, line)
    
    def _on_category_change(self, event) -> None:
        self._load_phrases()
    
    def _on_save(self) -> None:
        text = self.text.get("1.0", tk.END).strip()
        
        category_name = self.category_var.get()
        show_all = category_name == "全部"
        category_id = self._get_category_id(category_name) if not show_all else None
        
        if show_all:
            self.config_manager.config.phrases.clear()
        else:
            self.config_manager.config.phrases = [
                p for p in self.config_manager.config.phrases 
                if p.category_id != category_id
            ]
        
        if text:
            lines = [line.strip() for line in text.split("\n") if line.strip()]
            
            for i, line in enumerate(lines, 1):
                if "=" not in line:
                    messagebox.showwarning(t('warning'), t('warning_format_error', i), parent=self)
                    return
                
                parts = line.split("=", 1)
                name = parts[0].strip()
                content = parts[1].strip()
                
                if not name:
                    messagebox.showwarning(t('warning'), t('warning_line_name_empty', i), parent=self)
                    return
                if not content:
                    messagebox.showwarning(t('warning'), t('warning_line_content_empty', i), parent=self)
                    return
                
                target_cat = category_id if not show_all else ""
                self.config_manager.add_phrase(name, content, target_cat, self.hidden_var.get())
        
        self.config_manager.save()
        self.result = True
        self.destroy()
    
    def _on_cancel(self) -> None:
        self.destroy()
    
    def _export_to_clipboard(self) -> None:
        text = self.text.get("1.0", tk.END).strip()
        if text:
            self.clipboard_clear()
            self.clipboard_append(text)
            messagebox.showinfo("提示", "已复制到剪贴板", parent=self)
    
    def _import_from_clipboard(self) -> None:
        try:
            text = self.clipboard_get()
            current = self.text.get("1.0", tk.END).strip()
            if current:
                self.text.insert(tk.END, "\n" + text)
            else:
                self.text.insert(tk.END, text)
            messagebox.showinfo("提示", "已从剪贴板导入", parent=self)
        except:
            messagebox.showwarning(t('warning'), t('clipboard_empty'), parent=self)


class CategoryDialog(tk.Toplevel):
    def __init__(self, parent, title: str, category: Optional[Category] = None):
        super().__init__(parent)
        self.title(title)
        self.result: Optional[str] = None
        self.category = category
        
        self.geometry("350x1")
        self.resizable(False, False)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        frame = ttk.Frame(self, padding=10)
        frame.pack(fill=tk.BOTH, expand=True)
        
        ttk.Label(frame, text="分类名称:").grid(row=0, column=0, sticky=tk.W, pady=5)
        self.name_entry = ttk.Entry(frame, width=30)
        self.name_entry.grid(row=0, column=1, pady=5, padx=(5, 0))
        
        if self.category:
            self.name_entry.insert(0, self.category.name)
        
        btn_frame = ttk.Frame(frame)
        btn_frame.grid(row=1, column=0, columnspan=2, pady=15)
        
        ttk.Button(btn_frame, text="确定", command=self._on_ok, width=10).pack(side=tk.LEFT, padx=5)
        ttk.Button(btn_frame, text="取消", command=self._on_cancel, width=10).pack(side=tk.LEFT, padx=5)
        
        self.name_entry.focus_set()
    
    def _on_ok(self) -> None:
        name = self.name_entry.get().strip()
        if not name:
            messagebox.showwarning(t('warning'), t('warning_input_category_name'), parent=self)
            return
        self.result = name
        self.destroy()
    
    def _on_cancel(self) -> None:
        self.destroy()


class PasswordGeneratorDialog(tk.Toplevel):
    """密码生成器对话框"""
    def __init__(self, parent, config_manager: ConfigManager):
        super().__init__(parent)
        self.parent = parent
        self.config_manager = config_manager
        self.title(t('dialog_password_generator'))
        
        self.geometry("500x1")
        self.resizable(False, False)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        import random
        import string
        
        theme = self.config_manager.get_theme()
        self.configure(bg=theme.bg_color)
        
        frame = tk.Frame(self, bg=theme.bg_color, padx=20, pady=20)
        frame.pack(fill=tk.BOTH, expand=True)
        
        # 标题
        tk.Label(frame, text=t('dialog_password_generator'), bg=theme.bg_color, fg=theme.accent_color,
                font=('Microsoft YaHei UI', 14, 'bold')).pack(anchor=tk.W)
        
        # 密码长度
        length_frame = tk.Frame(frame, bg=theme.bg_color)
        length_frame.pack(fill=tk.X, pady=(15, 8))
        
        tk.Label(length_frame, text=t('label_password_length'), bg=theme.bg_color, fg=theme.fg_color,
                font=('Microsoft YaHei UI', 11)).pack(side=tk.LEFT)
        
        config = self.config_manager.config
        self.length_var = tk.IntVar(value=config.password_length)
        length_spin = tk.Spinbox(length_frame, from_=1, to=64, width=8,
                                 textvariable=self.length_var,
                                 font=('Microsoft YaHei UI', 11))
        length_spin.pack(side=tk.LEFT, padx=10)
        
        # 字符类型选择
        type_frame = tk.Frame(frame, bg=theme.bg_color)
        type_frame.pack(fill=tk.X, pady=8)
        
        tk.Label(type_frame, text=t('label_char_types'), bg=theme.bg_color, fg=theme.fg_color,
                font=('Microsoft YaHei UI', 11)).pack(anchor=tk.W)
        
        type_inner = tk.Frame(type_frame, bg=theme.bg_color)
        type_inner.pack(fill=tk.X, pady=5)
        
        self.upper_var = tk.BooleanVar(value=config.password_uppercase)
        self.lower_var = tk.BooleanVar(value=config.password_lowercase)
        self.digits_var = tk.BooleanVar(value=config.password_digits)
        self.symbols_var = tk.BooleanVar(value=config.password_symbols)
        
        tk.Checkbutton(type_inner, text=t('char_uppercase'), variable=self.upper_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=('Microsoft YaHei UI', 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=5)
        tk.Checkbutton(type_inner, text=t('char_lowercase'), variable=self.lower_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=('Microsoft YaHei UI', 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=5)
        tk.Checkbutton(type_inner, text=t('char_digits'), variable=self.digits_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=('Microsoft YaHei UI', 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=5)
        tk.Checkbutton(type_inner, text=t('char_symbols'), variable=self.symbols_var,
                      bg=theme.bg_color, fg=theme.fg_color,
                      font=('Microsoft YaHei UI', 10), selectcolor=theme.button_bg,
                      activebackground=theme.bg_color).pack(side=tk.LEFT, padx=5)
        
        # 生成的密码显示
        result_frame = tk.Frame(frame, bg=theme.list_bg, bd=1, relief="solid")
        result_frame.pack(fill=tk.X, pady=15)
        
        self.password_var = tk.StringVar()
        self.password_entry = tk.Entry(result_frame, textvariable=self.password_var,
                                       font=('Consolas', 14), bg=theme.list_bg, fg=theme.list_fg,
                                       relief="flat", readonlybackground=theme.list_bg)
        self.password_entry.pack(fill=tk.X, padx=10, pady=10)
        self.password_entry.config(state='readonly')
        
        # 操作按钮
        btn_frame = tk.Frame(frame, bg=theme.bg_color)
        btn_frame.pack(fill=tk.X, pady=(5, 15))
        
        tk.Button(btn_frame, text=t('btn_generate'), command=self._generate_password,
                 bg=theme.accent_color, fg="white", relief="flat",
                 font=('Microsoft YaHei UI', 10), padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        tk.Button(btn_frame, text=t('btn_copy'), command=self._copy_password,
                 bg=theme.button_bg, fg=theme.button_fg, relief="flat",
                 font=('Microsoft YaHei UI', 10), padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        tk.Button(btn_frame, text=t('btn_add_to_list'), command=self._add_to_list,
                 bg=theme.button_bg, fg=theme.button_fg, relief="flat",
                 font=('Microsoft YaHei UI', 10), padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        
        # 保存设置按钮
        tk.Button(btn_frame, text=t('btn_save_settings'), command=self._save_settings,
                 bg=theme.button_bg, fg=theme.button_fg, relief="flat",
                 font=('Microsoft YaHei UI', 10), padx=15, pady=6, cursor="hand2").pack(side=tk.LEFT, padx=5)
        
        # 关闭按钮
        tk.Button(frame, text=t('btn_close'), command=self.destroy,
                 bg=theme.button_bg, fg=theme.button_fg, relief="flat",
                 font=('Microsoft YaHei UI', 10), padx=20, pady=6, cursor="hand2").pack(pady=5)
        
        # 初始生成一个密码
        self._generate_password()
    
    def _generate_password(self) -> None:
        import random
        import string
        
        length = max(1, self.length_var.get())  # 确保长度大于0
        self.length_var.set(length)  # 更新显示
        chars = ""
        
        if self.upper_var.get():
            chars += string.ascii_uppercase
        if self.lower_var.get():
            chars += string.ascii_lowercase
        if self.digits_var.get():
            chars += string.digits
        if self.symbols_var.get():
            chars += "!@#$%^&*()_+-=[]{}|;:,.<>?"
        
        if not chars:
            chars = string.ascii_letters + string.digits
        
        password = ''.join(random.choice(chars) for _ in range(length))
        self.password_var.set(password)
    
    def _copy_password(self) -> None:
        password = self.password_var.get()
        if password:
            self.clipboard_clear()
            self.clipboard_append(password)
            # 显示临时提示
            self._show_toast(t('password_copied'))
    
    def _show_toast(self, message: str) -> None:
        """显示临时提示"""
        theme = self.config_manager.get_theme()
        toast = tk.Toplevel(self)
        toast.overrideredirect(True)
        toast.attributes("-topmost", True)
        
        label = tk.Label(toast, text=message, bg=theme.accent_color, fg="white",
                        font=('Microsoft YaHei UI', 10), padx=15, pady=8)
        label.pack()
        
        # 计算位置
        self.update_idletasks()
        x = self.winfo_x() + (self.winfo_width() - toast.winfo_reqwidth()) // 2
        y = self.winfo_y() + self.winfo_height() // 2
        toast.geometry(f"+{x}+{y}")
        
        # 1.5秒后自动关闭
        toast.after(1500, toast.destroy)
    
    def _add_to_list(self) -> None:
        password = self.password_var.get()
        if password:
            # 弹出添加短语对话框，预填密码
            dialog = PhraseDialog(self.parent, t('dialog_add_phrase'), self.config_manager,
                                 initial_name=password, initial_content=password)
            if dialog.result:
                name, content, category_name, hidden = dialog.result
                category_id = None
                if category_name and category_name != t('no_category'):
                    for cat in self.config_manager.config.categories:
                        if cat.name == category_name:
                            category_id = cat.id
                            break
                self.config_manager.add_phrase(name, content, category_id, hidden)
                self.parent._load_phrases()
    
    def _save_settings(self) -> None:
        """保存密码生成器设置为默认值"""
        self.config_manager.config.password_length = max(1, self.length_var.get())
        self.config_manager.config.password_uppercase = self.upper_var.get()
        self.config_manager.config.password_lowercase = self.lower_var.get()
        self.config_manager.config.password_digits = self.digits_var.get()
        self.config_manager.config.password_symbols = self.symbols_var.get()
        self.config_manager.save()
        self._show_toast(t('settings_saved'))


class MainWindow(NoFocusWindow):
    def __init__(self, config_manager: ConfigManager):
        super().__init__()
        self.config_manager = config_manager
        self.text_output = TextOutput()
        self.current_category_id: Optional[str] = None
        self.hotkey_manager = HotkeyManager()
        self._visible = True
        self._quitting = False
        self._single_instance = SingleInstance(on_show_callback=self._show_window)
        
        # 初始化DPI缩放器
        self.dpi_scaler = DPIScaler(self)
        
        self._version = self._get_version()
        set_language(self.config_manager.config.language)
        self.title(f"{t('app_name')} v{self._version}")
        self.geometry("780x820")
        self.attributes("-topmost", True)
        
        # 启用透明度支持（如果平台支持）
        try:
            self.attributes("-alpha", 1.0)
        except:
            pass
        
        self._set_icon()
        self._apply_theme()
        self._create_widgets()
        self._load_categories()
        self._load_phrases()
        self._setup_bindings()
        self._setup_hotkey()
        self._setup_tray()
        self._single_instance.start_server()
        
        self.protocol("WM_DELETE_WINDOW", self._on_close)
    
    def _create_search_icon(self, theme: Theme):
        try:
            from PIL import Image, ImageDraw, ImageTk
            size = 16
            img = Image.new('RGBA', (size, size), (0, 0, 0, 0))
            draw = ImageDraw.Draw(img)
            
            color = theme.button_fg if theme.button_fg.startswith('#') else '#64748b'
            
            center = 6
            radius = 4
            draw.ellipse([center-radius, center-radius, center+radius, center+radius], 
                        outline=color, width=1.5)
            draw.line([center+3, center+3, size-2, size-2], fill=color, width=1.5)
            
            return ImageTk.PhotoImage(img)
        except:
            return None
    
    def _get_version(self) -> str:
        import sys
        from pathlib import Path
        
        if getattr(sys, 'frozen', False):
            try:
                import win32api
                exe_path = sys.executable
                info = win32api.GetFileVersionInfo(exe_path, "\\")
                ms = info['FileVersionMS']
                ls = info['FileVersionLS']
                return f"{win32api.HIWORD(ms)}.{win32api.LOWORD(ms)}.{win32api.HIWORD(ls)}.{win32api.LOWORD(ls)}"
            except:
                return "0.1.0"
        else:
            try:
                import tomllib
                pyproject_path = Path(__file__).parent.parent.parent / "pyproject.toml"
                if pyproject_path.exists():
                    with open(pyproject_path, "rb") as f:
                        data = tomllib.load(f)
                        return data.get("project", {}).get("version", "0.1.0")
            except:
                pass
            return "0.1.0"
    
    def _set_icon(self) -> None:
        from pathlib import Path
        import sys
        
        if getattr(sys, 'frozen', False):
            base_path = Path(sys._MEIPASS)
        else:
            base_path = Path(__file__).parent
        
        icon_path = base_path / "quick_phrase" / "assets" / "icon.ico"
        
        if icon_path.exists():
            self.iconbitmap(str(icon_path))
            self.iconphoto(True, tk.PhotoImage(file=str(icon_path.with_suffix('.png'))))
        
        if sys.platform == "win32":
            import ctypes
            app_id = "quick_phrase.app.1.0"
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID(app_id)
    
    def _setup_tray(self) -> None:
        from pathlib import Path
        import sys
        
        if getattr(sys, 'frozen', False):
            base_path = Path(sys._MEIPASS)
        else:
            base_path = Path(__file__).parent
        
        icon_path = base_path / "quick_phrase" / "assets" / "icon.png"
        
        self._tray = SystemTray(
            on_show=self._show_window,
            on_quit=self._quit_app,
            icon_path=icon_path if icon_path.exists() else None
        )
        self._tray.start()
    
    def _show_window(self) -> None:
        self.deiconify()
        self._visible = True
        self.lift()
        self.focus_force()
        # 添加淡入动画
        self._fade_in()
    
    def _fade_in(self, alpha=0.0) -> None:
        """窗口淡入动画"""
        try:
            alpha += 0.1
            if alpha <= 1.0:
                self.attributes("-alpha", alpha)
                self.after(30, self._fade_in, alpha)
            else:
                self.attributes("-alpha", 1.0)
        except:
            pass
    
    def _fade_out(self, alpha=1.0) -> None:
        """窗口淡出动画"""
        try:
            alpha -= 0.1
            if alpha >= 0.0:
                self.attributes("-alpha", alpha)
                self.after(30, self._fade_out, alpha)
            else:
                self.attributes("-alpha", 0.0)
                self.withdraw()
        except:
            self.withdraw()
    
    def _quit_app(self) -> None:
        self._quitting = True
        self.hotkey_manager.stop()
        self._tray.stop()
        self._single_instance.stop()
        self.destroy()
    
    def _setup_hotkey(self) -> None:
        hotkey = self.config_manager.config.hotkey
        self.hotkey_manager.register(hotkey, self._toggle_window)
    
    def _toggle_window(self) -> None:
        if self._visible:
            # 使用淡出动画
            self._fade_out()
            self._visible = False
        else:
            self.deiconify()
            self._visible = True
            # 使用淡入动画
            self._fade_in()
    
    def _on_close(self) -> None:
        if self._quitting:
            self.hotkey_manager.stop()
            self._tray.stop()
            self.destroy()
        else:
            # 使用淡出动画
            self._fade_out()
            self._visible = False
    
    def _apply_theme(self) -> None:
        theme = self.config_manager.get_theme()
        
        self.configure(bg=theme.bg_color)
        
        style = ttk.Style()
        style.theme_use("clam")
        
        style.configure("TFrame", background=theme.bg_color)
        style.configure("TLabel", background=theme.bg_color, foreground=theme.fg_color, font=("Microsoft YaHei UI", 11))
        
        style.configure("TButton", 
            background=theme.button_bg, 
            foreground=theme.button_fg,
            font=("Microsoft YaHei UI", 11),
            padding=(4, 2),
            relief="flat"
        )
        style.map("TButton",
            background=[("active", theme.accent_color), ("pressed", theme.accent_color)],
            foreground=[("active", "#ffffff"), ("pressed", "#ffffff")],
            relief=[("pressed", "flat"), ("active", "flat")]
        )
        
        style.configure("TCheckbutton", 
            background=theme.bg_color, 
            foreground=theme.fg_color,
            font=("Microsoft YaHei UI", 11)
        )
        style.map("TCheckbutton",
            background=[("active", theme.bg_color)]
        )
        
        style.configure("TLabelframe", background=theme.bg_color, foreground=theme.fg_color)
        style.configure("TLabelframe.Label", 
            background=theme.bg_color, 
            foreground=theme.fg_color,
            font=("Microsoft YaHei UI", 11, "bold")
        )
        
        style.configure("TEntry", 
            fieldbackground=theme.list_bg, 
            foreground=theme.list_fg,
            font=("Microsoft YaHei UI", 11),
            padding=5
        )
        
        style.configure("TCombobox", 
            fieldbackground=theme.list_bg, 
            foreground=theme.list_fg,
            font=("Microsoft YaHei UI", 11),
            padding=5
        )
        
        style.configure("Treeview", 
            background=theme.list_bg, 
            foreground=theme.list_fg, 
            fieldbackground=theme.list_bg,
            font=("Microsoft YaHei UI", 11),
            rowheight=28
        )
        style.configure("Treeview.Heading", 
            background=theme.button_bg, 
            foreground=theme.button_fg,
            font=("Microsoft YaHei UI", 11, "bold"),
            padding=5
        )
        style.map("Treeview", 
            background=[("selected", theme.select_bg)], 
            foreground=[("selected", theme.select_fg)]
        )
        
        style.configure("TScrollbar", 
            background=theme.button_bg, 
            troughcolor=theme.bg_color,
            arrowsize=12
        )
        style.configure("TPanedwindow", background=theme.bg_color)
        
        style.configure("Toolbar.TFrame", background=theme.bg_color)
        style.configure("Status.TLabel", 
            background=theme.bg_color, 
            foreground=theme.fg_color,
            font=("Microsoft YaHei UI", 12)
        )
        
        style.configure("Small.TButton",
            font=("Microsoft YaHei UI", 12),
            padding=(4, 2),
            width=3
        )
        
        style.configure("Accent.TButton",
            background=theme.accent_color,
            foreground="#ffffff",
            font=("Microsoft YaHei UI", 11, "bold"),
            padding=(10, 5)
        )
        style.map("Accent.TButton",
            background=[("active", theme.button_bg)],
            foreground=[("active", theme.fg_color)]
        )
    
    def _create_widgets(self) -> None:
        self._configure_styles()
        theme = self.config_manager.get_theme()
        
        # 主容器
        main_container = tk.Frame(self, bg=theme.bg_color)
        main_container.pack(fill=tk.BOTH, expand=True, padx=20, pady=20)
        
        # 顶部区域：搜索栏 + 菜单
        top_bar = tk.Frame(main_container, bg=theme.bg_color)
        top_bar.pack(fill=tk.X, pady=(0, 20))
        
        # 搜索框 - 圆角设计
        search_frame = tk.Frame(top_bar, bg=theme.list_bg, bd=0, relief="flat")
        search_frame.pack(side=tk.LEFT, fill=tk.X, expand=True)
        
        # 添加圆角效果（通过调整边框和背景实现）
        search_frame.configure(bg=theme.list_bg, highlightbackground=theme.border_color, 
                               highlightthickness=1, bd=0)
        
        search_icon = self._create_search_icon(theme)
        if search_icon:
            search_icon_label = tk.Label(search_frame, image=search_icon, bg=theme.list_bg)
            search_icon_label.image = search_icon
            search_icon_label.pack(side=tk.LEFT, padx=(8, 4))
        else:
            tk.Label(search_frame, text="🔍", bg=theme.list_bg, fg=theme.button_fg,
                    font=("Microsoft YaHei UI", 12)).pack(side=tk.LEFT, padx=(8, 4))
        
        self.search_var = tk.StringVar()
        self.search_var.trace("w", self._on_search)
        search_entry = tk.Entry(search_frame, textvariable=self.search_var,
                               bg=theme.list_bg, fg=theme.fg_color,
                               font=("Microsoft YaHei UI", 11),
                               relief="flat", highlightthickness=0)
        search_entry.pack(side=tk.LEFT, fill=tk.X, expand=True, padx=(0, 8), pady=6)
        
        # 菜单按钮 - 圆形设计
        self._menu_btn = tk.Button(top_bar, text="☰", 
                                  bg=theme.button_bg, fg=theme.fg_color,
                                  font=("Segoe UI Emoji", 9),
                                  relief="flat", padx=6, pady=3, cursor="hand2")
        self._menu_btn.pack(side=tk.RIGHT, padx=(6, 0))
        self._menu_btn.bind("<Button-1>", self._show_main_menu)
        # 添加悬停效果
        self._menu_btn.bind("<Enter>", lambda e: self._menu_btn.configure(bg=theme.hover_color))
        self._menu_btn.bind("<Leave>", lambda e: self._menu_btn.configure(bg=theme.button_bg))
        self._create_main_menu()
        
        # 主内容区域
        content_frame = tk.Frame(main_container, bg=theme.bg_color)
        content_frame.pack(fill=tk.BOTH, expand=True)
        
        # 左侧分类面板 - 圆角设计
        cat_frame = tk.Frame(content_frame, bg=theme.list_bg, bd=0, relief="flat")
        cat_frame.pack(side=tk.LEFT, fill=tk.Y, padx=(0, 16))
        cat_frame.configure(highlightbackground=theme.border_color, highlightthickness=1)
        
        # 分类标题栏
        cat_header = tk.Frame(cat_frame, bg=theme.button_bg, height=48)
        cat_header.pack(fill=tk.X)
        cat_header.pack_propagate(False)
        
        tk.Label(cat_header, text=f"📁 {t('category')}", bg=theme.button_bg,
                fg=theme.accent_color, font=("Segoe UI", 11, "bold")).pack(side=tk.LEFT, padx=12, pady=12)
        
        cat_btn_frame = tk.Frame(cat_header, bg=theme.button_bg)
        cat_btn_frame.pack(side=tk.RIGHT, padx=10)
        
        # 分类按钮 - 圆形设计
        add_cat_btn = tk.Button(cat_btn_frame, text="➕", command=self._add_category,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=("Segoe UI Emoji", 12), relief="flat", padx=8, pady=4, cursor="hand2")
        add_cat_btn.pack(side=tk.LEFT, padx=3)
        
        del_cat_btn = tk.Button(cat_btn_frame, text="➖", command=self._delete_category,
                 bg=theme.button_bg, fg=theme.button_fg,
                 font=("Segoe UI Emoji", 12), relief="flat", padx=8, pady=4, cursor="hand2")
        del_cat_btn.pack(side=tk.LEFT, padx=3)
        
        # 分类列表
        self.category_list = tk.Listbox(
            cat_frame, selectmode=tk.SINGLE, height=18,
            font=("Microsoft YaHei UI", 12), activestyle="none",
            highlightthickness=0, bd=0, relief="flat",
            bg=theme.list_bg, fg=theme.list_fg,
            selectbackground=theme.select_bg, selectforeground=theme.select_fg,
            width=12
        )
        self.category_list.pack(fill=tk.BOTH, expand=True, padx=8, pady=8)
        self.category_list.bind("<<ListboxSelect>>", self._on_category_select)
        # 添加悬停效果
        self.category_list.bind("<Motion>", self._on_category_hover)
        self.category_list.bind("<Leave>", self._on_category_leave)
        # 添加右键菜单
        self.category_list.bind("<Button-3>", self._show_category_context_menu)
        self._create_category_context_menu()
        
        # 右侧短语面板 - 圆角设计
        phrase_frame = tk.Frame(content_frame, bg=theme.list_bg, bd=0, relief="flat")
        phrase_frame.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)
        phrase_frame.configure(highlightbackground=theme.border_color, highlightthickness=1)
        
        # 短语标题栏
        phrase_header = tk.Frame(phrase_frame, bg=theme.button_bg, height=48)
        phrase_header.pack(fill=tk.X)
        phrase_header.pack_propagate(False)
        
        tk.Label(phrase_header, text=f"📝 {t('phrase_list')}", bg=theme.button_bg,
                fg=theme.accent_color, font=("Segoe UI", 11, "bold")).pack(side=tk.LEFT, padx=12, pady=12)
        
        # 添加按钮
        btn_frame = tk.Frame(phrase_header, bg=theme.button_bg)
        btn_frame.pack(side=tk.RIGHT, padx=10)
        
        # 添加短语按钮 - 圆角设计
        add_phrase_btn = tk.Button(btn_frame, text=f"➕ {t('menu_add')}", command=self._add_phrase,
                 bg=theme.accent_color, fg="white",
                 font=("Segoe UI", 11), relief="flat", padx=14, pady=8, cursor="hand2")
        add_phrase_btn.pack(side=tk.LEFT, padx=2)
        
        # 短语列表
        list_frame = tk.Frame(phrase_frame, bg=theme.list_bg)
        list_frame.pack(fill=tk.BOTH, expand=True, padx=8, pady=8)
        
        columns = ("name", "content")
        self.tree = ttk.Treeview(list_frame, columns=columns, show="headings", 
                                 selectmode="browse", style="Custom.Treeview")
        self.tree.heading("name", text="名称", anchor=tk.W)
        self.tree.heading("content", text="内容", anchor=tk.W)
        self.tree.column("name", width=160, minwidth=120, anchor=tk.W)
        self.tree.column("content", width=280, minwidth=180, anchor=tk.W)
        
        scrollbar = ttk.Scrollbar(list_frame, orient=tk.VERTICAL, 
                                  command=self.tree.yview, 
                                  style="Custom.Vertical.TScrollbar")
        self.tree.configure(yscrollcommand=scrollbar.set)
        
        self.tree.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)
        scrollbar.pack(side=tk.RIGHT, fill=tk.Y)
        
        # 底部状态栏
        status_bar = tk.Frame(main_container, bg=theme.bg_color)
        status_bar.pack(fill=tk.X, pady=(16, 0))
        
        self.status_label = tk.Label(status_bar, 
                                      text=t('status_hint'),
                                     bg=theme.bg_color, fg=theme.fg_color,
                                     font=("Microsoft YaHei UI", 11))
        self.status_label.pack(side=tk.LEFT)
        
        self._apply_theme_to_widgets()
    
    def _configure_styles(self) -> None:
        theme = self.config_manager.get_theme()
        style = ttk.Style()
        
        # 配置全局字体 - 国风字体
        self.option_add("*Font", ("Microsoft YaHei UI", 10))
        # 备用字体，确保跨平台兼容性
        self.option_add("*Label.Font", ("Microsoft YaHei UI", 10))
        self.option_add("*Button.Font", ("Microsoft YaHei UI", 9))
        self.option_add("*Entry.Font", ("Microsoft YaHei UI", 10))
        
        # 主框架样式
        style.configure("Toolbar.TFrame", background=theme.bg_color)
        style.configure("Status.TFrame", background=theme.bg_color)
        style.configure("Status.TLabel", 
                        background=theme.bg_color, 
                        foreground=theme.fg_color,
                        font=("Microsoft YaHei UI", 11))
        
        # 按钮样式 - 现代化圆角效果
        style.configure("TButton",
                        padding=(12, 8),
                        font=("Microsoft YaHei UI", 11),
                        relief="flat",
                        borderwidth=0)
        style.map("TButton",
                  background=[("active", theme.hover_color), ("pressed", theme.border_color)],
                  foreground=[("active", theme.fg_color), ("pressed", theme.fg_color)])
        
        # 强调按钮样式
        style.configure("Accent.TButton",
                        background=theme.accent_color,
                        foreground="#ffffff",
                        font=("Microsoft YaHei UI", 11, "bold"),
                        padding=(16, 8),
                        borderwidth=0)
        style.map("Accent.TButton",
                  background=[("active", theme.select_bg), ("pressed", theme.button_bg)],
                  foreground=[("active", "#ffffff"), ("pressed", theme.fg_color)])
        
        # 小按钮样式（用于工具栏图标按钮）
        style.configure("Icon.TButton",
                        padding=(8, 6),
                        font=("Segoe UI Emoji", 11),
                        width=3,
                        borderwidth=0)
        
        # 标签框架样式
        style.configure("TLabelframe", 
                        background=theme.bg_color,
                        foreground=theme.fg_color,
                        relief="solid",
                        borderwidth=1)
        style.configure("TLabelframe.Label", 
                        background=theme.bg_color,
                        foreground=theme.accent_color,
                        font=("Microsoft YaHei UI", 12, "bold"),
                        padding=(8, 4))
        
        # Treeview 样式 - 现代化
        style.configure("Custom.Treeview",
                        background=theme.list_bg,
                        foreground=theme.list_fg,
                        fieldbackground=theme.list_bg,
                        font=("Microsoft YaHei UI", 12),
                        rowheight=36,
                        relief="flat",
                        borderwidth=0)
        style.configure("Custom.Treeview.Heading",
                        background=theme.button_bg,
                        foreground=theme.fg_color,
                        font=("Microsoft YaHei UI", 12, "bold"),
                        relief="flat",
                        padding=(12, 10))
        style.map("Custom.Treeview",
                  background=[("selected", theme.select_bg), ("focus", theme.select_bg)],
                  foreground=[("selected", theme.select_fg), ("focus", theme.select_fg)])
        
        # 滚动条样式
        style.configure("Custom.Vertical.TScrollbar",
                        background=theme.button_bg,
                        troughcolor=theme.bg_color,
                        width=10,
                        relief="flat",
                        borderwidth=0)
        style.map("Custom.Vertical.TScrollbar",
                  background=[("active", theme.accent_color), ("pressed", theme.select_bg)])
        
        # 输入框样式
        style.configure("TEntry",
                        padding=(10, 8),
                        relief="solid",
                        borderwidth=1,
                        fieldbackground=theme.list_bg,
                        foreground=theme.list_fg)
        
        # 分隔线样式
        style.configure("TSeparator",
                        background=theme.button_bg,
                        borderwidth=1)
    
    def _apply_theme_to_widgets(self) -> None:
        theme = self.config_manager.get_theme()
        
        self.category_list.configure(
            bg=theme.list_bg,
            fg=theme.list_fg,
            selectbackground=theme.select_bg,
            selectforeground=theme.select_fg,
            font=("Microsoft YaHei UI", 12)
        )
        
        self._configure_styles()
    
    def _setup_bindings(self) -> None:
        self.tree.bind("<Button-1>", self._on_phrase_click)
        self.tree.bind("<Return>", self._on_phrase_enter)
        self.tree.bind("<Button-3>", self._show_context_menu)
        self.tree.bind("<Alt-Up>", lambda e: self._move_up())
        self.tree.bind("<Alt-Down>", lambda e: self._move_down())
        self.bind("<Escape>", lambda e: self.withdraw())
        self._create_context_menu()
    
    def _load_categories(self, select_index: int = 0) -> None:
        self.category_list.delete(0, tk.END)
        self.category_list.insert(tk.END, t('all'))
        for category in self.config_manager.config.categories:
            self.category_list.insert(tk.END, category.name)
        self.category_list.selection_set(select_index)
    
    def _on_category_select(self, event) -> None:
        selection = self.category_list.curselection()
        if not selection:
            return
        
        index = selection[0]
        if index == 0:
            self.current_category_id = None
        else:
            categories = self.config_manager.config.categories
            if index - 1 < len(categories):
                self.current_category_id = categories[index - 1].id
            else:
                self.current_category_id = None
        
        self._load_phrases()
    
    def _load_phrases(self) -> None:
        if self.current_category_id is None:
            phrases = self.config_manager.config.phrases
        else:
            phrases = self.config_manager.get_phrases_by_category(self.current_category_id)
        self._populate_tree(phrases)
    
    def _populate_tree(self, phrases: list[PhraseItem]) -> None:
        for item in self.tree.get_children():
            self.tree.delete(item)
        
        for phrase in phrases:
            display_content = "********" if phrase.hidden else phrase.content
            self.tree.insert("", tk.END, iid=phrase.id, values=(phrase.name, display_content))
    
    def _on_search(self, *args) -> None:
        query = self.search_var.get().lower()
        
        if self.current_category_id is None:
            base_phrases = self.config_manager.config.phrases
        else:
            base_phrases = self.config_manager.get_phrases_by_category(self.current_category_id)
        
        if not query:
            self._populate_tree(base_phrases)
        else:
            filtered = [
                p for p in base_phrases
                if query in p.name.lower() or query in p.content.lower()
            ]
            self._populate_tree(filtered)
    
    def _get_selected_phrase(self) -> Optional[PhraseItem]:
        selection = self.tree.selection()
        if not selection:
            return None
        
        phrase_id = selection[0]
        for phrase in self.config_manager.config.phrases:
            if phrase.id == phrase_id:
                return phrase
        return None
    
    def _output_phrase(self, phrase: PhraseItem) -> None:
        self.withdraw()
        self.after(50, lambda: self._do_output(phrase))
    
    def _do_output(self, phrase: PhraseItem) -> None:
        self.text_output.type_text(phrase.content)
        
        if self.config_manager.config.keep_window_open:
            self.after(100, self.deiconify)
    
    def _on_phrase_click(self, event) -> None:
        item = self.tree.identify("item", event.x, event.y)
        if item:
            self.after(10, lambda: self._output_selected())
    
    def _output_selected(self) -> None:
        phrase = self._get_selected_phrase()
        if phrase:
            self._output_phrase(phrase)
    
    def _on_phrase_enter(self, event) -> None:
        self._output_selected()
    
    def _add_phrase(self) -> None:
        dialog = PhraseDialog(self, t('dialog_add_phrase'), self.config_manager)
        if dialog.result:
            name, content, category_id, hidden = dialog.result
            if not category_id and self.current_category_id:
                category_id = self.current_category_id
            self.config_manager.add_phrase(name, content, category_id, hidden)
            self._load_phrases()
    
    def _edit_phrase(self) -> None:
        phrase = self._get_selected_phrase()
        if not phrase:
            messagebox.showwarning(t('warning'), t('warning_select_phrase'), parent=self)
            return
        
        dialog = PhraseDialog(self, t('dialog_edit_phrase'), self.config_manager, phrase)
        if dialog.result:
            name, content, category_id, hidden = dialog.result
            self.config_manager.update_phrase(phrase.id, name=name, content=content, category_id=category_id, hidden=hidden)
            self._load_phrases()
    
    def _delete_phrase(self) -> None:
        phrase = self._get_selected_phrase()
        if not phrase:
            messagebox.showwarning(t('warning'), t('warning_select_phrase'), parent=self)
            return
        
        if messagebox.askyesno(t('confirm'), t('confirm_delete', phrase.name), parent=self):
            self.config_manager.delete_phrase(phrase.id)
            self._load_phrases()
    
    def _create_main_menu(self) -> None:
        self._main_menu = tk.Menu(self, tearoff=0)
        self._main_menu.add_command(label=t('menu_batch_add'), command=self._batch_add_phrase)
        self._main_menu.add_command(label=t('menu_batch_edit'), command=self._batch_edit_phrase)
        self._main_menu.add_separator()
        self._main_menu.add_command(label=t('menu_password_generator'), command=self._open_password_generator)
        self._main_menu.add_separator()
        self.keep_open_var = tk.BooleanVar(value=self.config_manager.config.keep_window_open)
        self._main_menu.add_checkbutton(
            label=t('menu_keep_open'),
            variable=self.keep_open_var,
            command=self._on_keep_open_change
        )
        self._main_menu.add_separator()
        self._main_menu.add_command(label=t('menu_settings'), command=self._open_settings)
        self._main_menu.add_command(label=f"{t('menu_about')} v{self._version}", command=self._show_about)
    
    def _open_password_generator(self) -> None:
        PasswordGeneratorDialog(self, self.config_manager)
    
    def _show_about(self) -> None:
        messagebox.showinfo(
            t('menu_about'),
            t('about_text', self._version),
            parent=self
        )
    
    def _show_main_menu(self, event) -> None:
        self._main_menu.post(event.x_root, event.y_root)
    
    def _create_context_menu(self) -> None:
        self._context_menu = tk.Menu(self, tearoff=0)
        self._context_menu.add_command(label=t('menu_edit'), command=self._edit_phrase)
        self._context_menu.add_command(label=t('menu_delete'), command=self._delete_phrase)
        self._context_menu.add_separator()
        self._context_menu.add_command(label=t('menu_move_up'), command=self._move_up)
        self._context_menu.add_command(label=t('menu_move_down'), command=self._move_down)
    
    def _show_context_menu(self, event) -> None:
        item = self.tree.identify_row(event.y)
        if item:
            self.tree.selection_set(item)
            self._context_menu.post(event.x_root, event.y_root)
    
    def _on_category_hover(self, event) -> None:
        """分类列表悬停效果"""
        pass
    
    def _on_category_leave(self, event) -> None:
        """鼠标离开分类列表时的处理"""
        pass
    
    def _move_up(self) -> None:
        phrase = self._get_selected_phrase()
        if not phrase:
            messagebox.showwarning(t('warning'), t('warning_select_phrase'), parent=self)
            return
        
        if self.current_category_id is None:
            phrases = self.config_manager.config.phrases
            index = next((i for i, p in enumerate(phrases) if p.id == phrase.id), -1)
            
            if index <= 0:
                return
            
            phrases[index], phrases[index - 1] = phrases[index - 1], phrases[index]
        else:
            phrases = [p for p in self.config_manager.config.phrases if p.category_id == self.current_category_id]
            index = next((i for i, p in enumerate(phrases) if p.id == phrase.id), -1)
            
            if index <= 0:
                return
            
            phrase1 = phrases[index]
            phrase2 = phrases[index - 1]
            
            all_phrases = self.config_manager.config.phrases
            idx1 = next(i for i, p in enumerate(all_phrases) if p.id == phrase1.id)
            idx2 = next(i for i, p in enumerate(all_phrases) if p.id == phrase2.id)
            all_phrases[idx1], all_phrases[idx2] = all_phrases[idx2], all_phrases[idx1]
        
        self.config_manager.save()
        self._load_phrases()
        self.tree.selection_set(phrase.id)
    
    def _move_down(self) -> None:
        phrase = self._get_selected_phrase()
        if not phrase:
            messagebox.showwarning(t('warning'), t('warning_select_phrase'), parent=self)
            return
        
        if self.current_category_id is None:
            phrases = self.config_manager.config.phrases
            index = next((i for i, p in enumerate(phrases) if p.id == phrase.id), -1)
            
            if index < 0 or index >= len(phrases) - 1:
                return
            
            phrases[index], phrases[index + 1] = phrases[index + 1], phrases[index]
        else:
            phrases = [p for p in self.config_manager.config.phrases if p.category_id == self.current_category_id]
            index = next((i for i, p in enumerate(phrases) if p.id == phrase.id), -1)
            
            if index < 0 or index >= len(phrases) - 1:
                return
            
            phrase1 = phrases[index]
            phrase2 = phrases[index + 1]
            
            all_phrases = self.config_manager.config.phrases
            idx1 = next(i for i, p in enumerate(all_phrases) if p.id == phrase1.id)
            idx2 = next(i for i, p in enumerate(all_phrases) if p.id == phrase2.id)
            all_phrases[idx1], all_phrases[idx2] = all_phrases[idx2], all_phrases[idx1]
        
        self.config_manager.save()
        self._load_phrases()
        self.tree.selection_set(phrase.id)
    
    def _on_keep_open_change(self) -> None:
        self.config_manager.set_keep_window_open(self.keep_open_var.get())
    
    def _batch_add_phrase(self) -> None:
        dialog = BatchAddDialog(self, self.config_manager)
        if dialog.result:
            for name, content, category_id, hidden in dialog.result:
                if not category_id and self.current_category_id:
                    category_id = self.current_category_id
                self.config_manager.add_phrase(name, content, category_id, hidden)
            self._load_phrases()
    
    def _batch_edit_phrase(self) -> None:
        dialog = BatchEditDialog(self, self.config_manager)
        if dialog.result:
            self._load_phrases()
    
    def _open_settings(self) -> None:
        dialog = SettingsDialog(self, self.config_manager)
        if dialog.config_changed:
            self._load_categories()
            self._load_phrases()
        if dialog.theme_changed:
            self._apply_theme()
            self._apply_theme_to_widgets()
            messagebox.showinfo("提示", "主题已更改，部分效果可能需要重启程序才能完全生效", parent=self)
        if dialog.hotkey_changed:
            self.hotkey_manager.update_hotkey(self.config_manager.config.hotkey)
            messagebox.showinfo("提示", f"快捷键已更改为 {self.config_manager.config.hotkey.upper()}", parent=self)
    
    def _add_category(self) -> None:
        dialog = CategoryDialog(self, "添加分类")
        if dialog.result:
            self.config_manager.add_category(dialog.result)
            self._load_categories()
    
    def _edit_category(self) -> None:
        selection = self.category_list.curselection()
        if not selection or selection[0] == 0:
            messagebox.showwarning(t('warning'), t('warning_select_category'), parent=self)
            return
        
        index = selection[0] - 1
        categories = self.config_manager.config.categories
        if index >= len(categories):
            return
        
        category = categories[index]
        dialog = CategoryDialog(self, "编辑分类", category)
        if dialog.result:
            self.config_manager.update_category(category.id, dialog.result)
            self._load_categories()
    
    def _delete_category(self) -> None:
        selection = self.category_list.curselection()
        if not selection or selection[0] == 0:
            messagebox.showwarning(t('warning'), t('warning_select_category'), parent=self)
            return
        
        index = selection[0] - 1
        categories = self.config_manager.config.categories
        if index >= len(categories):
            return
        
        category = categories[index]
        if messagebox.askyesno(t('confirm'), t('confirm_delete_category', category.name), parent=self):
            self.config_manager.delete_category(category.id)
            self.current_category_id = None
            self._load_categories()
            self._load_phrases()
    
    def _create_category_context_menu(self) -> None:
        """创建分类右键菜单"""
        self._category_menu = tk.Menu(self, tearoff=0)
        self._category_menu.add_command(label=t('menu_edit'), command=self._edit_category)
        self._category_menu.add_command(label=t('menu_delete'), command=self._delete_category)
        self._category_menu.add_separator()
        self._category_menu.add_command(label=t('menu_move_up'), command=self._move_category_up)
        self._category_menu.add_command(label=t('menu_move_down'), command=self._move_category_down)
    
    def _show_category_context_menu(self, event) -> None:
        """显示分类右键菜单"""
        index = self.category_list.nearest(event.y)
        if index >= 0:
            self.category_list.selection_clear(0, tk.END)
            self.category_list.selection_set(index)
            self._category_menu.post(event.x_root, event.y_root)
    
    def _move_category_up(self) -> None:
        """上移分类"""
        selection = self.category_list.curselection()
        if not selection or selection[0] <= 1:
            return
        
        index = selection[0] - 1
        categories = self.config_manager.config.categories
        if index <= 0 or index >= len(categories):
            return
        
        # 交换位置
        categories[index], categories[index - 1] = categories[index - 1], categories[index]
        self.config_manager.save()
        self._load_categories(selection[0] - 1)
    
    def _move_category_down(self) -> None:
        """下移分类"""
        selection = self.category_list.curselection()
        if not selection or selection[0] == 0:
            return
        
        index = selection[0] - 1
        categories = self.config_manager.config.categories
        if index < 0 or index >= len(categories) - 1:
            return
        
        # 交换位置
        categories[index], categories[index + 1] = categories[index + 1], categories[index]
        self.config_manager.save()
        self._load_categories(selection[0] + 1)


class SettingsDialog(tk.Toplevel):
    def __init__(self, parent, config_manager: ConfigManager):
        super().__init__(parent)
        self.parent = parent
        self.config_manager = config_manager
        self.config_changed = False
        self.theme_changed = False
        self.hotkey_changed = False
        
        self.title(t('dialog_settings'))
        self.geometry("800x1")
        self.resizable(False, False)
        self.transient(parent)
        self.grab_set()
        
        self._create_widgets()
        
        # 自动调整高度
        self.update_idletasks()
        self.geometry("")
        
        self.wait_window(self)
    
    def _create_widgets(self) -> None:
        frame = ttk.Frame(self, padding=15)
        frame.pack(fill=tk.BOTH, expand=True)
        
        ttk.Label(frame, text=f"{t('label_hotkey')}:").grid(row=0, column=0, sticky=tk.W, pady=5)
        
        self.hotkey_var = tk.StringVar(value=self.config_manager.config.hotkey.upper())
        hotkey_entry = ttk.Entry(frame, textvariable=self.hotkey_var, width=30)
        hotkey_entry.grid(row=0, column=1, pady=5, padx=(5, 0), sticky=tk.W)
        hotkey_entry.bind("<FocusIn>", self._start_hotkey_record)
        hotkey_entry.bind("<FocusOut>", self._stop_hotkey_record)
        hotkey_entry.bind("<Key>", self._record_hotkey)
        
        self._recording = False
        self._recorded_keys = []
        
        ttk.Label(frame, text=f"{t('label_config_path')}:").grid(row=1, column=0, sticky=tk.W, pady=5)
        
        self.path_var = tk.StringVar(value=str(self.config_manager.config_path))
        path_entry = ttk.Entry(frame, textvariable=self.path_var, width=50)
        path_entry.grid(row=1, column=1, pady=5, padx=(5, 0))
        
        ttk.Button(frame, text="浏览", command=self._browse_path, width=6).grid(row=1, column=2, padx=5)
        
        ttk.Label(frame, text=t('label_theme')).grid(row=2, column=0, sticky=tk.W, pady=5)
        
        theme_keys = list(PRESET_THEMES.keys())
        theme_display_names = [t(f'theme_{k}') for k in theme_keys]
        self._theme_key_to_name = dict(zip(theme_keys, theme_display_names))
        self._theme_name_to_key = dict(zip(theme_display_names, theme_keys))
        
        current_theme_name = self._theme_key_to_name.get(
            self.config_manager.config.theme_name, 
            self.config_manager.config.theme_name
        )
        self.theme_var = tk.StringVar(value=current_theme_name)
        self.theme_combo = ttk.Combobox(frame, textvariable=self.theme_var, values=theme_display_names, width=47, state="readonly")
        self.theme_combo.grid(row=2, column=1, pady=5, padx=(5, 0), sticky=tk.W)
        
        self.theme_combo.bind("<<ComboboxSelected>>", self._on_theme_select)
        
        ttk.Label(frame, text=t('label_language')).grid(row=3, column=0, sticky=tk.W, pady=5)
        
        languages = get_available_languages()
        language_display_names = [get_language_name(lang) for lang in languages]
        self._lang_key_to_name = dict(zip(languages, language_display_names))
        self._lang_name_to_key = dict(zip(language_display_names, languages))
        
        current_lang_name = self._lang_key_to_name.get(
            self.config_manager.config.language,
            self.config_manager.config.language
        )
        self.language_var = tk.StringVar(value=current_lang_name)
        self.language_combo = ttk.Combobox(frame, textvariable=self.language_var, values=language_display_names, width=47, state="readonly")
        self.language_combo.grid(row=3, column=1, pady=5, padx=(5, 0), sticky=tk.W)
        
        info_frame = ttk.LabelFrame(frame, text=t('settings_info_frame'), padding=10)
        info_frame.grid(row=4, column=0, columnspan=3, sticky=tk.EW, pady=15)
        
        ttk.Label(info_frame, text=t('settings_info_hotkey')).pack(anchor=tk.W)
        ttk.Label(info_frame, text=t('settings_info_config')).pack(anchor=tk.W)
        ttk.Label(info_frame, text=t('settings_info_create')).pack(anchor=tk.W)
        ttk.Label(info_frame, text=t('settings_info_theme')).pack(anchor=tk.W)
        
        btn_frame = ttk.Frame(frame)
        btn_frame.grid(row=5, column=0, columnspan=3, pady=10)
        
        ttk.Button(btn_frame, text=t('btn_ok'), command=self._on_ok, width=10).pack(side=tk.LEFT, padx=5)
        ttk.Button(btn_frame, text=t('btn_cancel'), command=self._on_cancel, width=10).pack(side=tk.LEFT, padx=5)
    
    def _start_hotkey_record(self, event) -> None:
        self._recording = True
        self._recorded_keys = []
        self.hotkey_var.set(t('hotkey_recording'))
    
    def _stop_hotkey_record(self, event) -> None:
        self._recording = False
        if self._recorded_keys:
            hotkey_str = "+".join(self._recorded_keys)
            self.hotkey_var.set(hotkey_str.upper())
        else:
            self.hotkey_var.set(self.config_manager.config.hotkey.upper())
    
    def _record_hotkey(self, event) -> str:
        if not self._recording:
            return "break"
        
        key_name = event.keysym.lower()
        
        key_map = {
            "control_l": "ctrl",
            "control_r": "ctrl",
            "shift_l": "shift",
            "shift_r": "shift",
            "alt_l": "alt",
            "alt_r": "alt",
            "win_l": "win",
            "win_r": "win",
        }
        
        if key_name in key_map:
            key_name = key_map[key_name]
        
        if key_name not in self._recorded_keys:
            self._recorded_keys.append(key_name)
        
        if len(self._recorded_keys) >= 2:
            hotkey_str = "+".join(self._recorded_keys)
            self.hotkey_var.set(hotkey_str.upper())
            self._recording = False
        
        return "break"
    
    def _on_theme_select(self, event) -> None:
        pass
    
    def _browse_path(self) -> None:
        current_path = self.path_var.get()
        initial_dir = None
        if current_path:
            from pathlib import Path
            p = Path(current_path)
            if p.parent.exists():
                initial_dir = str(p.parent)
        
        file_path = filedialog.asksaveasfilename(
            parent=self,
            title="选择配置文件",
            initialdir=initial_dir,
            defaultextension=".json",
            filetypes=[("JSON文件", "*.json"), ("所有文件", "*.*")]
        )
        
        if file_path:
            self.path_var.set(file_path)
    
    def _on_ok(self) -> None:
        new_path = self.path_var.get().strip()
        if not new_path:
            messagebox.showwarning(t('warning'), t('warning_input_config_path'), parent=self)
            return
        
        from pathlib import Path
        new_path = Path(new_path)
        
        if str(new_path) != str(self.config_manager.config_path):
            self.config_manager.config_path = new_path
            self.config_manager.load()
            self.config_changed = True
        
        theme_display_name = self.theme_var.get()
        new_theme = self._theme_name_to_key.get(theme_display_name, theme_display_name)
        if new_theme != self.config_manager.config.theme_name:
            self.config_manager.set_theme(new_theme)
            self.theme_changed = True
        
        lang_display_name = self.language_var.get()
        new_language = self._lang_name_to_key.get(lang_display_name, lang_display_name)
        if new_language != self.config_manager.config.language:
            self.config_manager.set_language(new_language)
        
        new_hotkey = self.hotkey_var.get().strip().lower()
        if new_hotkey and new_hotkey != self.config_manager.config.hotkey:
            self.config_manager.set_hotkey(new_hotkey)
            self.hotkey_changed = True
        
        self.destroy()
    
    def _on_cancel(self) -> None:
        self.destroy()


def run(config_path: Optional[str] = None) -> None:
    config_manager = ConfigManager(config_path)
    app = MainWindow(config_manager)
    app.mainloop()
