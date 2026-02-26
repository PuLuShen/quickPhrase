import sys
import socket
import threading
from pathlib import Path


class SingleInstance:
    PORT = 19527
    
    def __init__(self, on_show_callback=None):
        self.on_show_callback = on_show_callback
        self._socket = None
        self._running = False
    
    def is_already_running(self) -> bool:
        try:
            test_socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            test_socket.settimeout(0.1)
            result = test_socket.connect_ex(('127.0.0.1', self.PORT))
            test_socket.close()
            return result == 0
        except:
            return False
    
    def notify_existing_instance(self) -> bool:
        try:
            notify_socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            notify_socket.settimeout(1.0)
            notify_socket.connect(('127.0.0.1', self.PORT))
            notify_socket.sendall(b'SHOW')
            notify_socket.close()
            return True
        except:
            return False
    
    def start_server(self) -> None:
        self._socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self._socket.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self._socket.bind(('127.0.0.1', self.PORT))
        self._socket.listen(1)
        self._running = True
        
        thread = threading.Thread(target=self._listen, daemon=True)
        thread.start()
    
    def _listen(self) -> None:
        while self._running:
            try:
                self._socket.settimeout(0.5)
                conn, addr = self._socket.accept()
                try:
                    data = conn.recv(1024)
                    if data == b'SHOW' and self.on_show_callback:
                        self.on_show_callback()
                finally:
                    conn.close()
            except socket.timeout:
                continue
            except:
                break
    
    def stop(self) -> None:
        self._running = False
        if self._socket:
            try:
                self._socket.close()
            except:
                pass
