use std::{
    io::Read,
    net::{Ipv4Addr, SocketAddrV4, TcpListener, TcpStream},
};
#[derive(Debug)]
struct TCPServer {
    socket: SocketAddrV4,
    listener: TcpListener,
}

impl std::ops::Deref for TCPServer {
    type Target = SocketAddrV4;

    fn deref(&self) -> &Self::Target {
        &self.socket
    }
}
impl TCPServer {
    pub fn new(_socket: SocketAddrV4) -> Self {
        TCPServer {
            socket: _socket,
            listener: TcpListener::bind(_socket).unwrap(),
        }
    }
    pub fn start(self) {
        println!(r#"Listening on:{:1}"#, self.socket);
        for stream in self.listener.incoming() {
            match stream {
                Ok(mut stream) => self.handle_connection(&mut stream),
                Err(stream) => eprintln!("There was an error with a stream,{:1}", stream),
            }
        }
    }

    fn handle_connection(&self, _stream: &mut TcpStream) {
        println!("Connected with :{:1}", _stream.peer_addr().unwrap());
        let mut data: Vec<u8> = Vec::with_capacity(1024);
        let result = _stream.read_exact(&mut data);
        assert!(result.is_ok());
    }
}

impl Default for TCPServer {
    fn default() -> Self {
        let a = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8888);
        Self::new(a)
    }
}
#[cfg(test)]
mod test {
    #[test]
    fn test_http() {
        todo!();
    }
}
