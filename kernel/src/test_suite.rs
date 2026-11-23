#![allow(dead_code)]

use crate::ipc::{Message, MessageHeader, MessageType, MpcPort};
use crate::memory_map::MemoryMap;
use crate::pmm::Pmm;
use crate::scheduler::Scheduler;

pub fn test_pmm_allocation() {
    let mock_map = MemoryMap::mock_usable_region(0x100000, 0x20000);
    let mut pmm = Pmm::new(&mock_map);

    let addr1 = pmm.allocate_page(4096);
    let addr2 = pmm.allocate_page(4096);

    assert!(addr1.is_some());
    assert!(addr2.is_some());
    assert_ne!(addr1, addr2);
}

pub fn test_pmm_deallocation() {
    let mock_map = MemoryMap::mock_usable_region(0x100000, 0x20000);
    let mut pmm = Pmm::new(&mock_map);

    let addr = pmm.allocate_page(4096).unwrap();
    unsafe { pmm.deallocate_page(addr, 4096) };

    assert_eq!(pmm.current_usage, 0);
}

pub fn test_scheduler_queue() {
    let mut scheduler = Scheduler::new();

    scheduler.add_ready_thread(1);
    scheduler.add_ready_thread(2);
    scheduler.schedule();

    assert_eq!(scheduler.current_thread, 1);
}

pub fn test_ipc_send_receive() {
    let mut port = MpcPort::new(10);
    let msg = Message {
        header: MessageHeader {
            msg_type: MessageType::Data,
            sender_id: 1,
            receiver_id: 2,
            payload_len: 0,
        },
        payload: [0; 256],
    };

    assert!(port.send(msg).is_ok());
    assert!(port.receive().is_some());
}
