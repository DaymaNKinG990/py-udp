use pyo3::prelude::*;
use pyo3::wrap_pyfunction;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::net::UdpSocket;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use tokio::sync::mpsc;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UdpError {
    #[error("Socket not bound. Call bind() first.")]
    NotBound,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// UDP server implementation with Python bindings
pub struct UdpServer {
    pub(crate) socket: Option<Arc<UdpSocket>>,
    pub(crate) runtime: Runtime,
    pub(crate) handlers: Arc<Mutex<HashMap<String, PyObject>>>,
    pub(crate) is_running: Arc<Mutex<bool>>,
    pub(crate) task_handle: Option<JoinHandle<()>>,
    pub(crate) sender: Option<mpsc::UnboundedSender<(Vec<u8>, String)>>,
}

impl UdpServer {
    pub fn new() -> PyResult<Self> {
        let runtime = Runtime::new().map_err(|e| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string())
        })?;

        Ok(UdpServer {
            socket: None,
            runtime,
            handlers: Arc::new(Mutex::new(HashMap::new())),
            is_running: Arc::new(Mutex::new(false)),
            task_handle: None,
            sender: None,
        })
    }

    pub fn bind(&mut self, addr: &str) -> PyResult<()> {
        let runtime = &self.runtime;
        runtime.block_on(async {
            let socket = UdpSocket::bind(addr).await.map_err(|e| {
                PyErr::new::<pyo3::exceptions::PyOSError, _>(e.to_string())
            })?;
            self.socket = Some(Arc::new(socket));
            Ok(())
        })
    }

    pub fn start(&mut self, _py: Python) -> PyResult<()> {
        if self.socket.is_none() {
            return Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Socket not bound. Call bind() first.",
            ));
        }

        let socket = self.socket.as_ref().unwrap().clone();
        let handlers = self.handlers.clone();
        let is_running = self.is_running.clone();
        
        // Create channel for sending messages
        let (tx, mut rx) = mpsc::unbounded_channel::<(Vec<u8>, String)>();
        self.sender = Some(tx);

        let task_handle = self.runtime.spawn(async move {
            *is_running.lock().unwrap() = true;
            let mut buf = [0; 1024];

            loop {
                tokio::select! {
                    // Receive from network
                    result = socket.recv_from(&mut buf) => {
                        match result {
                            Ok((len, src)) => {
                                let data = buf[..len].to_vec();
                                let src_addr = src.to_string();
                                
                                // Handle message in Python - use spawn_blocking to avoid GIL issues
                                let handlers_clone = handlers.clone();
                                tokio::task::spawn_blocking(move || {
                                    Python::with_gil(|py| {
                                        if let Ok(handlers) = handlers_clone.lock() {
                                            if let Some(handler) = handlers.get("message") {
                                                let args = (data, src_addr);
                                                if let Err(e) = handler.call1(py, args) {
                                                    eprintln!("Error calling message handler: {:?}", e);
                                                }
                                            }
                                        }
                                    });
                                });
                            }
                            Err(e) => {
                                eprintln!("Error receiving data: {}", e);
                                break;
                            }
                        }
                    }
                    
                    // Send messages from channel
                    msg = rx.recv() => {
                        if let Some((data, addr)) = msg {
                            if let Err(e) = socket.send_to(&data, &addr).await {
                                eprintln!("Error sending data: {}", e);
                            }
                        } else {
                            // Channel closed
                            break;
                        }
                    }
                }
            }
        });

        self.task_handle = Some(task_handle);
        Ok(())
    }

    pub fn stop(&mut self) -> PyResult<()> {
        *self.is_running.lock().unwrap() = false;
        
        // Close the sender to stop the task
        self.sender = None;
        
        if let Some(handle) = self.task_handle.take() {
            self.runtime.block_on(async {
                handle.abort();
                let _ = handle.await;
            });
        }
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        *self.is_running.lock().unwrap()
    }

    pub fn set_message_handler(&self, handler: PyObject) -> PyResult<()> {
        let mut handlers = self.handlers.lock().unwrap();
        handlers.insert("message".to_string(), handler);
        Ok(())
    }

    pub fn send_to(&self, data: &[u8], addr: &str) -> PyResult<usize> {
        if let Some(sender) = &self.sender {
            let data = data.to_vec();
            let addr = addr.to_string();
            let data_len = data.len();
            
            if let Err(e) = sender.send((data, addr)) {
                return Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                    format!("Failed to send message: {}", e)
                ));
            }
            
            // Return the data length as bytes sent
            Ok(data_len)
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Server not started. Call start() first.",
            ))
        }
    }

    pub fn local_addr(&self) -> PyResult<String> {
        if let Some(socket) = &self.socket {
            let runtime = &self.runtime;
            runtime.block_on(async {
                let addr = socket.local_addr().map_err(|e| {
                    PyErr::new::<pyo3::exceptions::PyOSError, _>(e.to_string())
                })?;
                Ok(addr.to_string())
            })
        } else {
            Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Socket not bound. Call bind() first.",
            ))
        }
    }
}

/// UDP client implementation with Python bindings
pub struct UdpClient {
    pub(crate) socket: Option<UdpSocket>,
    pub(crate) runtime: Runtime,
}

impl UdpClient {
    pub fn new() -> PyResult<Self> {
        let runtime = Runtime::new().map_err(|e| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string())
        })?;

        Ok(UdpClient {
            socket: None,
            runtime,
        })
    }

    pub fn bind(&mut self, addr: &str) -> PyResult<()> {
        let runtime = &self.runtime;
        runtime.block_on(async {
            let socket = UdpSocket::bind(addr).await.map_err(|e| {
                PyErr::new::<pyo3::exceptions::PyOSError, _>(e.to_string())
            })?;
            self.socket = Some(socket);
            Ok(())
        })
    }

    pub fn send_to(&self, data: &[u8], addr: &str) -> PyResult<usize> {
        if self.socket.is_none() {
            return Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Socket not bound. Call bind() first.",
            ));
        }

        let socket = self.socket.as_ref().unwrap();
        let runtime = &self.runtime;
        
        runtime.block_on(async {
            let sent = socket.send_to(data, addr).await.map_err(|e| {
                PyErr::new::<pyo3::exceptions::PyOSError, _>(e.to_string())
            })?;
            Ok(sent)
        })
    }

    pub fn recv_from(&self) -> PyResult<(Vec<u8>, String)> {
        if self.socket.is_none() {
            return Err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Socket not bound. Call bind() first.",
            ));
        }

        let socket = self.socket.as_ref().unwrap();
        let runtime = &self.runtime;
        
        runtime.block_on(async {
            let mut buf = [0; 1024];
            let (len, src) = socket.recv_from(&mut buf).await.map_err(|e| {
                PyErr::new::<pyo3::exceptions::PyOSError, _>(e.to_string())
            })?;
            Ok((buf[..len].to_vec(), src.to_string()))
        })
    }
}

// Python module implementation
#[pymodule]
fn _py_udp(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyUdpServer>()?;
    m.add_class::<PyUdpClient>()?;
    m.add_function(wrap_pyfunction!(create_udp_server, m)?)?;
    m.add_function(wrap_pyfunction!(create_udp_client, m)?)?;
    Ok(())
}

#[pyclass]
pub(crate) struct PyUdpServer {
    pub(crate) inner: UdpServer,
}

#[pymethods]
impl PyUdpServer {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(PyUdpServer {
            inner: UdpServer::new()?,
        })
    }

    fn bind(&mut self, addr: &str) -> PyResult<()> {
        self.inner.bind(addr)
    }

    fn start(&mut self, py: Python) -> PyResult<()> {
        self.inner.start(py)
    }

    fn stop(&mut self) -> PyResult<()> {
        self.inner.stop()
    }

    fn is_running(&self) -> bool {
        self.inner.is_running()
    }

    fn set_message_handler(&self, handler: PyObject) -> PyResult<()> {
        self.inner.set_message_handler(handler)
    }

    fn send_to(&self, data: &[u8], addr: &str) -> PyResult<usize> {
        self.inner.send_to(data, addr)
    }

    fn local_addr(&self) -> PyResult<String> {
        self.inner.local_addr()
    }
}

#[pyclass]
pub(crate) struct PyUdpClient {
    pub(crate) inner: UdpClient,
}

#[pymethods]
impl PyUdpClient {
    #[new]
    fn new() -> PyResult<Self> {
        Ok(PyUdpClient {
            inner: UdpClient::new()?,
        })
    }

    fn bind(&mut self, addr: &str) -> PyResult<()> {
        self.inner.bind(addr)
    }

    fn send_to(&self, data: &[u8], addr: &str) -> PyResult<usize> {
        self.inner.send_to(data, addr)
    }

    fn recv_from(&self) -> PyResult<(Vec<u8>, String)> {
        self.inner.recv_from()
    }
}

#[pyfunction]
pub(crate) fn create_udp_server() -> PyResult<PyUdpServer> {
    PyUdpServer::new()
}

#[pyfunction]
pub(crate) fn create_udp_client() -> PyResult<PyUdpClient> {
    PyUdpClient::new()
} 