use std::borrow::Cow;
use std::fs;
use std::net::{TcpStream};
use std::io::{Read};
use std::path::Path;
use std::{io::{Write}};

mod request;

#[derive(serde::Deserialize)]

pub struct Config{
    pub ports: Vec<i8>,
    pub parent_folder: String
}



#[derive(Debug)]
#[derive(PartialEq)]
pub enum RequestType{
    GET,
    POST,
    HEAD,
    OPTIONS,
    TRACE,
    PUT,
    DELETE,
    PATCH,
    CONNECT,
    UNKNOWN
}

// enum response_erros {
//     NOTfOUND,
//     Ok,
//     NOCONTENT,
// }

#[derive(Debug)]
#[derive(PartialEq)]
pub struct Client {
    pub method: RequestType,
    pub path: String,
    pub version: String,
    
}




impl Client{
    pub fn new(method: RequestType, path: String, version: String) -> Self{
        Self{
            method: method,
            path: path,
            version: version,
        }
    }
}






pub fn handle_stream(mut stream:TcpStream) -> Result<String, String>{
    let mut buffer: [u8; 1024] = [0; 1024];
    let config: Config = match get_config(){
        Ok(res) => {
            res
        },
        Err(err) =>{
            return Err(format!("{:?}",err));
        }
    };

    let parent_folder = config.parent_folder;

    let bytes_read = match stream.read(&mut buffer){
        Ok(bytes) =>{
            bytes
        },
        Err(err) => {
           return Err(format!("{:?}",err));
        }
    };
       
    
    
    let request: Cow<'_, str> = String::from_utf8_lossy(&buffer[..bytes_read]);
    let client = match read_client_request(request){
        Ok(res) => {
            res
        },
        Err(err) => {
            return Err(format!("{:?}",err));
        }
    };

    let mut new_path = parent_folder.clone();
    new_path.push_str(&client.path);

    let path = Path::new(&new_path);
    if path.exists(){ 
        let bytes = match fs::read(&path){
            Ok(res) => {
                res
            },
            Err(err) =>{
                return Err(format!("{:?}",err))
            }
        };
       
        let status_code = "200 OK";
        match write_to_client(&mut stream, status_code, bytes) {
            Ok(_) => return Ok("Client Connected".to_string()),

            Err(err) => return Err(err)
        };

    }else{
        let mut new_path: String = parent_folder.clone();
        new_path.push_str("/notfound.html");
        let bytes: Vec<u8> = match fs::read(new_path){
            Ok(res) => res,
            Err(err) => return Err(format!("{:?}",err))

        };
        let status_code = "404 NOT FOUND";
        match write_to_client(&mut stream, status_code, bytes) {
            Ok(_) => return Ok("404 Page Not Found".to_string()),
            Err(err) => return Err(err)
        }
    }

}

pub fn get_config() -> Result<Config,String> {

    let path = Path::new("src/config.json");
    if !path.exists(){
        return Err(format!("could not read file"));
    }

    let data = match fs::read_to_string("src/config.json"){
        Ok(res) => res,
        Err(err) => {return Err(format!("{:?}",err));}
    };

    let config: Config = match serde_json::from_str(&data){
        Ok(res) => {
            res
        },
        Err(err) =>{
            return Err(format!("{:?}",err));
        }
    };

    Ok(config)
}

pub fn read_client_request(client_request: Cow<'_, str>) -> Result<Client,String> {
    let first_line = match client_request.lines().find(|line| !line.trim().is_empty()) {
        Some(res) => {
            res
        },
        None =>{
            return Err(format!("Request is empty"));
        }
    };
    
    let mut parts = first_line.split_whitespace();
    let method = match parts.next(){
        Some(res) => {
            match res {
                "GET" =>{
                    RequestType::GET
                },
                "POST" => {
                    RequestType::POST
                }
                _ =>{
                    return Err(format!("Invalid request method"))
                }
            }
        },
        None => {
            return Err(format!("Invalid request"))
        }
    };

    let path = match parts.next(){
        Some(res) => {
            if res == "/" {
                "/index.html".to_string()
            }else{
                res.to_string()
            }
        },
        None => "/index.html".to_string()
    };
       
    let version = match parts.next(){
        Some(res) => res.to_string(),
        None =>  return Err(format!("Invalid request"))
    };

    
    Ok(Client::new(
        method,
        path,
        version
    ))

}



pub fn write_to_client(stream: &mut TcpStream,status_code: &str, bytes: Vec<u8>) -> Result<String,String>{
    
    let header = format!(
        "HTTP/1.1 {}\r\n\
        Content-Length: {}\r\n\
        Connection: close\r\n\r\n",
        status_code,
        bytes.len()
    );


    if let Err(err) = stream.write_all(header.as_bytes()) {
        return Err(err.to_string());
    }

    if let Err(err) = stream.write_all(&bytes) {
        return Err(err.to_string());
    }

    Ok(String::from("Message Sent"))
}


#[cfg(test)]
mod tests{
    use std::{net::{TcpListener, Shutdown}};
    use super::*;

    #[test]
    fn test_ok_write_to_client(){

        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        // simulate client connection
        let mut client_stream:TcpStream = TcpStream::connect(addr).unwrap();
        

        let (mut stream, _) = listener.accept().unwrap();       
        let status_code = "200 OK";
        let bytes = b"Hello, world".to_vec();
        
        let _ = write_to_client(&mut stream, status_code, bytes);
        stream.flush().unwrap();
        stream.shutdown(Shutdown::Write).unwrap();

        let mut recieved:Vec<u8> = Vec::new();
        
        client_stream.read_to_end(&mut recieved).unwrap();
        let received_str = String::from_utf8_lossy(&recieved);

        assert!(received_str.contains("HTTP/1.1 200 OK"));
        assert!(received_str.contains("Content-Length: 12"));
        assert!(received_str.contains("Connection: close"));

        // Expected body
        assert!(received_str.contains("Hello, world"));
        
    }

    #[test]
    fn test_bad_write_to_client(){

        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        // simulate client connection
        let mut client_stream:TcpStream = TcpStream::connect(addr).unwrap();
        

        let (mut stream, _) = listener.accept().unwrap();       
        let status_code = "404 NOT FOUND";
        let bytes = b"Not Found".to_vec();
        
        let _ = write_to_client(&mut stream, status_code, bytes);
        stream.flush().unwrap();

        stream.shutdown(Shutdown::Write).unwrap();

        let mut recieved:Vec<u8> = Vec::new();
        
        client_stream.read_to_end(&mut recieved).unwrap();
        let received_str = String::from_utf8_lossy(&recieved);
        assert!(received_str.contains("HTTP/1.1 404 NOT FOUND"));
        assert!(received_str.contains("Content-Length: 9"));
        assert!(received_str.contains("Connection: close"));

        // Expected body
        assert!(received_str.contains("Not Found"));
        
    }


    #[test]
    fn test_good_read_client_request(){

        let sample_respons: Cow<'_, str> = Cow::from("GET /nothing HTTP/1.1
            Host: 127.0.0.1
            Connection: keep-alive
            sec-ch-ua: 'Chromium';v='142', 'Microsoft Edge';v='142', 'Not_A Brand';v='99'
            sec-ch-ua-mobile: ?0
            sec-ch-ua-platform: \"Windows;\"
            Upgrade-Insecure-Requests: 1
            User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36 Edg/142.0.0.0
            Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7
            Sec-Fetch-Site: none
            Sec-Fetch-Mode: navigate
            Sec-Fetch-User: ?1
            Sec-Fetch-Dest: document
            Accept-Encoding: gzip, deflate, br, zstd
            Accept-Language: en-US,en;q=0.9");

        let client:Client = match read_client_request(sample_respons){
            Ok(res) =>{
                res
            },
            Err(err) =>{
                return println!("{:?}",err)
            }
        };

        assert_eq!(client, Client{
            method: RequestType::GET,
            path: "/nothing".to_string(),
            version: "HTTP/1.1".to_string()
        } )

    }
    #[test]
    fn test_bad_read_client_request(){
        let sample_respons: Cow<'_, str> = Cow::from("
                POST / HTTP/1.1
                Host: 127.0.0.1
                User-Agent: curl/8.16.0
                Accept: */*
                Content-Length: 4
                Content-Type: application/x-www-form-urlencoded");

        let client:Client = match read_client_request(sample_respons){
            Ok(res) =>{
                res
            },
            Err(err) =>{
                return println!("{:?}",err)
            }
        };
        assert_eq!(client, Client{
            method: RequestType::POST,
            path: "/index.html".to_string(),
            version: "HTTP/1.1".to_string()
        } )
    }
}