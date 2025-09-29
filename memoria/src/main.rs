use sysinfo::System;

fn main() {
    // Crear objeto del sistema y refrescar información
    let mut sys = System::new_all();
    sys.refresh_all();

    // Obtener memoria total y usada (en KB)
    let total_mem = sys.total_memory();
    let used_mem = sys.used_memory();

    println!("Memoria total: {} MB", total_mem / 1024);
    println!("Memoria usada: {} MB", used_mem / 1024);
    println!("Memoria libre: {} MB", (total_mem - used_mem) / 1024);
}
