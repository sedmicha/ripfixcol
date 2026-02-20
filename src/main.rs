#![allow(unused)]

mod ipfix;

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn parse_template(
    elements_mgr: &ipfix::elements::ElementsManager,
    template_rec: &ipfix::proto::TemplateRecord,
) -> ipfix::templates::Template {
    ipfix::templates::Template {
        id: template_rec.id(),
        fields: template_rec
            .fields()
            .map(|field| ipfix::templates::TemplateField {
                element: elements_mgr.lookup(field.en(), field.id()).unwrap().clone(),
                length: field.length(),
            })
            .collect(),
    }
}

#[derive(Debug)]
struct MessageHolder {
    buffer: Vec<u8>,
    len: usize,
}

impl MessageHolder {
    fn message(&self) -> ipfix::proto::Message {
        ipfix::proto::Message {
            data: &self.buffer[0..self.len],
        }
    }
}

fn handle_client(
    mut stream: TcpStream,
    buffer_pool: &mut VecDeque<Vec<u8>>,
    template_mgr: &mut ipfix::templates::TemplateManager,
    elements_mgr: &ipfix::elements::ElementsManager,
) {
    println!("Got stream: {:?}", stream);

    // let mut buffer = [0u8; 4096];
    loop {
        let message = match read_message(&mut stream, buffer_pool) {
            Some(message) => message,
            None => break,
        };
        println!("Received message");
        handle_message(template_mgr, elements_mgr, &message);
        print_message(&message, elements_mgr);
    }
}

fn read_message(
    stream: &mut TcpStream,
    buffer_pool: &mut VecDeque<Vec<u8>>,
) -> Option<MessageHolder> {
    let mut buffer = buffer_pool.pop_back().unwrap();
    println!("==== Start reading message ====");

    if let Err(_) = stream.read_exact(&mut buffer[0..4]) {
        return None;
    }
    let len = u16::from_be_bytes([buffer[2], buffer[3]]);
    println!("Message has {} bytes", len);
    if let Err(_) = stream.read_exact(&mut buffer[4..len as usize]) {
        return None;
    }
    println!("Read {} bytes", len);

    Some(MessageHolder {
        buffer,
        len: len as usize,
    })
}

fn handle_message(
    template_mgr: &mut ipfix::templates::TemplateManager,
    elements_mgr: &ipfix::elements::ElementsManager,
    message: &MessageHolder,
) {
    for set in message.message().sets() {
        if set.is_template_set() {
            for template_rec in set.template_records() {
                let template = parse_template(elements_mgr, &template_rec);
                template_mgr.register(template);
            }
        } else if set.is_data_set() {
            let template = template_mgr.lookup(set.id()).unwrap();
            for rec in set.data_records(template) {
                for field in rec.fields() {
                    println!("{:?}\n", field.template);
                    println!("{:?}\n", field.read());
                }
            }
        }
    }
}

fn print_message(message: &MessageHolder, elements_mgr: &ipfix::elements::ElementsManager) {
    // let header = unsafe {
    //     let ptr = message.buffer.as_ptr() as *const IpfixMessageHeader;
    //     &*ptr
    // };

    let message = message.message();
    println!(
        "message: version={} length={} export_time={} seq_num={} odid={}",
        message.version(),
        message.length(),
        message.export_time(),
        message.seq_num(),
        message.odid()
    );

    for set in message.sets() {
        println!("  set: id={} length={}", set.id(), set.length());

        if set.id() == 2 {
            println!("  template set");
            for rec in set.template_records() {
                println!("    template id: {}", rec.id());
                for field in rec.fields() {
                    let elem = elements_mgr.lookup(field.en(), field.id()).unwrap();
                    println!("      field: {} {} {:?}", field.id(), field.en(), elem);
                }
            }
        }
    }
}

fn main() {
    println!("Hello, world!");

    let elements_mgr = ipfix::elements::load_elements("./elements.yml");
    println!("{:?}", elements_mgr);

    let mut template_mgr = ipfix::templates::TemplateManager::new();

    let listener = TcpListener::bind("0.0.0.0:4739").expect("Failed to bind address");

    let mut buffer_pool: VecDeque<Vec<u8>> = VecDeque::new();
    buffer_pool.resize_with(128, || vec![0u8; 65535]);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_client(stream, &mut buffer_pool, &mut template_mgr, &elements_mgr);
            }
            Err(err) => {
                println!("Connection failed: {}", err);
            }
        }
    }
}
