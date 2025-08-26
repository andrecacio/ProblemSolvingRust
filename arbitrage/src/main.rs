use std::sync::{Arc, Condvar};
use std::{sync::mpsc, thread, time::Duration};
use std::sync::Mutex;
use rand::Rng;



fn main() {
   let (tx, rx) = mpsc::channel(); //inizializzo il canale
   let num_threads = 4; //do il numero di thread
   let mut handles = vec![]; //vettore per la generazione dei thread e la successiva terminazione
   let vettore = Arc::new ((Mutex::new(vec![])), Condvar::new()); //risorsa condivisa tra thread

   for thread_id in 0..num_threads{
    let thread_tx = mpsc::Sender::clone(&tx);
    let vettore_clone = Arc::clone(&vettore);
    let handle = thread::spawn(move || { //Rust riesce a dedurre il tipo di handle grazie al principio di type inference    
        let mut rng = rand::rng;
        let delay_ms = rng.random_range(50..=2000);
        thread::sleep (Duration::from_millis(delay_ms));
        thread_tx.send(thread_id).unwrap();
        let (mutex, cvar) = &*vettore_clone;
            loop{ //loop di attesa per ricevere quello che viene mandato sul canale
                let mut guard = mutex.lock().unwrap();
                guard = cvar.wait_while(guard, |x| x.is_empty()).unwrap();
                if (guard[0] == thread_id){
                    guard.remove(0);
                    break;
                }
            }
    });
    handles.push(handle);
   }
   drop(tx);
   let (mutex, cvar) =&*vettore;
   for received in rx {
    mutex.lock().unwrap().push(received);
    cvar.notify_all();
   }
   for handle in handles{
    handle.join().unwrap();
   }
}
