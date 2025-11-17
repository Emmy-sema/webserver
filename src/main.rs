use std::net::{SocketAddr, TcpListener};
use websever::{get_config, handle_stream,Config};
mod request;
use dotenv::dotenv;
// use lib::Config;


fn main() {
    dotenv().ok();
    let mut addrs: Vec<SocketAddr> = vec![];

     let config: Config = match get_config(){
        Ok(res) => {
            res
        },
        Err(err) =>{
            println!("{:?}",err);
            return;
        }
    };
    // let ports: Vec<i32> = serde_json::from_str(&env::var("PORTS").unwrap());
    let ports = config.ports;
    for port in ports{
        addrs.push(SocketAddr::from(([127, 0, 0, 1], port as u16)));
    };
    
    let listener: TcpListener = match TcpListener::bind(&addrs[..]){
        Ok(stream) => {
            stream
        },
        Err(err) =>{
            println!("{:?}",err);
            return;
        }
    };

    
    // handle incomming streams
    for stream in listener.incoming(){
        
        let stream = match stream {
            Ok(stream) => stream,
            Err(err) => {
                println!("{:?}",err);
                return;
            }
        };

        match handle_stream(stream){
            
            Ok(res) => {
                println!("{:?}",res)
            },
            Err(err) =>{
                println!("{:?}",err);
            }
        }
        
    }   



}
