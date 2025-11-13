use std::sync::Arc;

fn main() {
    // A partir de um Arc, criamos um Weak
    let meu_arc: Arc<i32> = Arc::new(5);

    let meu_weak = Arc::downgrade(&meu_arc);

    // Devemos "promovê-la" para um Arc temporário
    // Isso retorna Option<Arc<T>>
    if let Some(arc_forte) = meu_weak.upgrade() {
        // Sucesso! Os dados ainda existem.
        println!("Dados: {}", *arc_forte);
    } else {
        // Os dados já foram liberados (o Arc original "morreu").
        println!("Os dados não existem mais.");
    }
}