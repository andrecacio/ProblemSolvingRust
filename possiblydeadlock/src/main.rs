use core::prelude::v1;
use std::sync::{Arc, Mutex};
use std::thread;


fn main() {
   let vec1 = Arc::new(Mutex::new(vec![1,2,3]));
   let vec2 = Arc::new(Mutex::new(vec![4,5,6]));

   let v1_clone1 = Arc::clone(&vec1);
   let handle1 = thread::spawn(move || {
        let mut v = v1_clone1.lock().unwrap(); 
        v.push(10);
        println!("T1 ha modificato vec1: {:?}", *v);

   });
   let v2_clone = Arc::clone(&vec2);
   let handle2 = thread::spawn(move || {
        let mut v = v2_clone.lock().unwrap();
        v.push(20);
        println!("T2 ha modificato vec2: {:?}", *v);
   }); 
   let v1_clone2 = Arc::clone(&vec1);
   let v2_clone2 =Arc::clone(&vec2);
   let handle3 = thread::spawn(move || {
    let mut v1 = v1_clone2.lock().unwrap();
    let mut v2 = v2_clone2.lock().unwrap(); 
    v1.push(30);
    v2.push(30);
    print!("T3 ha modificato entrambi");
   });
   let v1_clone3 = Arc::clone(&vec1);
   let v2_clone3 =Arc::clone(&vec2);
   let handle4 = thread::spawn(move || {
    let mut v1 = v1_clone3.lock().unwrap(); //se avessi fatto prima v2 e poi v1 attesa circolare ->deadlock
    let mut v2 = v2_clone3.lock().unwrap(); 
    v1.push(30);
    v2.push(30);
    print!("T3 ha modificato entrambi");
   });
   handle1.join().unwrap(); 
   handle2.join().unwrap();
   handle3.join().unwrap();
   handle4.join().unwrap();
   println!("Finale vec1 {:?} ", *vec1.lock().unwrap());
   println!("Finale vec2 {:?} ", *vec2.lock().unwrap());
   
}
