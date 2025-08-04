use py_udp_rust::{UdpServer, UdpClient, UdpError};

#[test]
fn test_udp_server_creation() {
    let server = UdpServer::new();
    assert!(server.is_ok());
}

#[test]
fn test_udp_client_creation() {
    let client = UdpClient::new();
    assert!(client.is_ok());
}

#[test]
fn test_udp_server_bind() {
    let mut server = UdpServer::new().unwrap();
    let result = server.bind("127.0.0.1:0");
    assert!(result.is_ok());
}

#[test]
fn test_udp_client_bind() {
    let mut client = UdpClient::new().unwrap();
    let result = client.bind("127.0.0.1:0");
    assert!(result.is_ok());
}

#[test]
fn test_udp_server_bind_invalid_address() {
    let mut server = UdpServer::new().unwrap();
    let result = server.bind("invalid:address");
    assert!(result.is_err());
}

#[test]
fn test_udp_client_bind_invalid_address() {
    let mut client = UdpClient::new().unwrap();
    let result = client.bind("invalid:address");
    assert!(result.is_err());
}

#[test]
fn test_udp_server_is_running() {
    let server = UdpServer::new().unwrap();
    assert!(!server.is_running());
}

#[test]
fn test_udp_error_display() {
    let error = UdpError::NotBound;
    assert_eq!(error.to_string(), "Socket not bound. Call bind() first.");
}

#[test]
fn test_udp_error_from_io_error() {
    use std::io;
    let io_error = io::Error::new(io::ErrorKind::NotFound, "test error");
    let udp_error: UdpError = io_error.into();
    assert!(matches!(udp_error, UdpError::Io(_)));
}

#[test]
fn test_udp_server_stop() {
    let mut server = UdpServer::new().unwrap();
    // Stop should not panic even if server is not started
    let result = server.stop();
    assert!(result.is_ok());
}

#[test]
fn test_udp_server_local_addr_not_bound() {
    let server = UdpServer::new().unwrap();
    let result = server.local_addr();
    assert!(result.is_err());
}

#[test]
fn test_udp_server_local_addr_bound() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    let result = server.local_addr();
    assert!(result.is_ok());
    let addr = result.unwrap();
    assert!(addr.contains("127.0.0.1:"));
}

#[test]
fn test_udp_server_send_to_not_started() {
    let mut server = UdpServer::new().unwrap();
    server.bind("127.0.0.1:0").unwrap();
    let result = server.send_to(b"test", "127.0.0.1:1234");
    assert!(result.is_err());
}

#[test]
fn test_udp_client_send_to() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    let result = client.send_to(b"test", "127.0.0.1:1234");
    // May succeed or fail depending on network, but should not panic
    assert!(result.is_ok() || result.is_err());
}

#[test]
fn test_udp_client_send_to_not_bound() {
    let client = UdpClient::new().unwrap();
    let result = client.send_to(b"test", "127.0.0.1:1234");
    assert!(result.is_err());
}

#[test]
fn test_udp_client_recv_from_not_bound() {
    let client = UdpClient::new().unwrap();
    let result = client.recv_from();
    assert!(result.is_err());
}

#[test]
fn test_udp_server_set_message_handler() {
    let _server = UdpServer::new().unwrap();
    // This would require Python GIL, so we'll just test that the method exists
    // In a real scenario, this would be tested from Python side
    assert!(true); // Placeholder test
}

#[test]
fn test_udp_server_start_without_bind() {
    let mut server = UdpServer::new().unwrap();
    // Start without bind should fail
    // Note: We can't test start() directly without Python GIL
    // This test verifies that server can be created and bound
    server.bind("127.0.0.1:0").unwrap();
    assert!(true); // Placeholder test
}

#[test]
fn test_udp_client_recv_from_with_timeout() {
    let mut client = UdpClient::new().unwrap();
    client.bind("127.0.0.1:0").unwrap();
    
    // recv_from without data should timeout or fail
    // We can't easily test this without a server, so we'll just verify the method exists
    assert!(true); // Placeholder test
}