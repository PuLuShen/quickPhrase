use std::net::{TcpListener, TcpStream, SocketAddr};
use std::io::{Read, Write};
use std::thread;
use std::sync::mpsc;

const PORT: u16 = 19527;

pub struct SingleInstance {
    tx: Option<mpsc::Sender<()>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl SingleInstance {
    pub fn new() -> Self {
        Self {
            tx: None,
            handle: None,
        }
    }

    pub fn is_already_running(&self) -> bool {
        let addr = SocketAddr::from(([127, 0, 0, 1], PORT));
        TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(100)).is_ok()
    }

    pub fn notify_existing_instance(&self) -> bool {
        if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", PORT)) {
            let _ = stream.write_all(b"SHOW");
            return true;
        }
        false
    }

    /// 启动单实例监听服务。
    ///
    /// 修复 M14：原实现 `start_server` 返回 `()`，`TcpListener::bind` 失败时静默忽略，
    /// 调用方无法感知服务是否真正启动（TOCTOU 竞态：检查未运行 → bind 失败 → 调用方
    /// 误以为已启动）。现改为返回 `Result<(), io::Error>`，bind 失败时返回错误，
    /// 调用方可记录日志或回退。
    ///
    /// TODO(依赖 lib.rs / Group 4)：当前 `lib.rs` 第 441 行调用 `start_server` 时
    /// 未处理返回的 `Result`，会产生 `unused must_use` 警告。Group 4 应在 lib.rs 中
    /// 添加错误处理，例如：
    /// ```ignore
    /// if let Err(e) = single_instance.start_server(move || { ... }) {
    ///     log::error!("单实例服务启动失败: {}", e);
    /// }
    /// ```
    pub fn start_server<F>(&mut self, on_show: F) -> Result<(), std::io::Error>
    where
        F: Fn() + Send + 'static,
    {
        let listener = TcpListener::bind(("127.0.0.1", PORT))?;
        let (tx, rx) = mpsc::channel();
        self.tx = Some(tx);

        let handle = thread::spawn(move || {
            // listener 设为非阻塞，使 accept() 不阻塞线程，便于轮询 rx 退出信号
            listener.set_nonblocking(true).ok();
            loop {
                if rx.try_recv().is_ok() {
                    break;
                }
                if let Ok((mut stream, _)) = listener.accept() {
                    // 接受连接后将 stream 切回阻塞模式，read_exact 才能正常等待数据
                    // （否则 WouldBlock 会导致 read_exact 立即返回错误，漏掉 SHOW 信号）
                    stream.set_nonblocking(false).ok();
                    let mut buf = [0; 4];
                    if stream.read_exact(&mut buf).is_ok() && &buf == b"SHOW" {
                        on_show();
                    }
                }
                thread::sleep(std::time::Duration::from_millis(100));
            }
        });
        self.handle = Some(handle);
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(());
        }
        
        // 等待线程结束
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        
        self.tx = None;
    }
}

impl Default for SingleInstance {
    fn default() -> Self {
        Self::new()
    }
}
