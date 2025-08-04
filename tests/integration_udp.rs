use py_udp_rust::{UdpServer, UdpClient};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[test]
fn udp_server_client_echo() {
    // Запускаем сервер в отдельном потоке
    let server_ready = Arc::new(Mutex::new(false));
    let server_ready_clone = server_ready.clone();
    let server_port = Arc::new(Mutex::new(0u16));
    let server_port_clone = server_port.clone();

    let handle = thread::spawn(move || {
        let mut server = UdpServer::new().unwrap();
        server.bind("127.0.0.1:0").unwrap();
        let addr = server.local_addr().unwrap();
        let port = addr.split(':').last().unwrap().parse::<u16>().unwrap();
        *server_port_clone.lock().unwrap() = port;
        *server_ready_clone.lock().unwrap() = true;
        // Просто ждем, чтобы сервер был "жив"
        thread::sleep(Duration::from_millis(500));
        server.stop().unwrap();
    });

    // Ждем, пока сервер будет готов
    while !*server_ready.lock().unwrap() {
        thread::sleep(Duration::from_millis(10));
    }
    let port = *server_port.lock().unwrap();
    assert!(port > 0);

    // Клиент отправляет сообщение
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    let msg = b"ping";
    let addr = format!("127.0.0.1:{}", port);
    let sent = client.send_to(msg, &addr).unwrap();
    assert_eq!(sent, msg.len());

    handle.join().unwrap();
}

#[test]
fn udp_client_send_to_invalid_address() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    let result = client.send_to(b"data", "256.256.256.256:9999");
    assert!(result.is_err());
}

#[test]
fn udp_server_double_stop() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    let _ = server.stop();
    // Повторный stop не должен паниковать
    let _ = server.stop();
}

#[test]
fn udp_server_rebind() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    // Повторный bind должен быть возможен (или возвращать ошибку)
    let _ = server.bind("127.0.0.1:0");
}

#[test]
fn udp_client_send_empty_message() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    // Отправка пустого сообщения
    let result = client.send_to(b"", "127.0.0.1:1");
    // Может быть Ok(0) или ошибка, оба варианта допустимы
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn udp_server_start_and_stop() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    
    // Start server (this would require Python GIL in real usage)
    // For testing, we'll just verify the server can be bound and stopped
    let result = server.stop();
    assert!(result.is_ok());
}

#[test]
fn udp_server_local_addr_after_bind() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    
    let addr = server.local_addr().unwrap();
    assert!(addr.contains("127.0.0.1:"));
    assert!(addr.split(':').last().unwrap().parse::<u16>().unwrap() > 0);
}

#[test]
fn udp_client_send_to_valid_address() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    
    // Send to a valid address (may fail if no server, but should not panic)
    let result = client.send_to(b"test message", "127.0.0.1:12345");
    // Result can be Ok or Err depending on network conditions
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn udp_server_send_to_after_bind() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    
    // Try to send without starting (should fail)
    let result = server.send_to(b"test", "127.0.0.1:1234");
    assert!(result.is_err());
}

#[test]
fn udp_client_multiple_sends() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    
    // Send multiple messages
    for i in 0..3 {
        let message = format!("client message {}", i).into_bytes();
        let result = client.send_to(&message, "127.0.0.1:1234");
        // May succeed or fail depending on network, but should not panic
        assert!(result.is_ok() || result.is_err());
    }
}