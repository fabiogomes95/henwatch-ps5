//! A passagem de texto entre a página e o Rust, pela memória do WebAssembly.
use crate::Session;
use std::{
    alloc::{Layout, alloc, dealloc},
    cell::RefCell,
};

thread_local! {
    static SESSION: RefCell<Session> = RefCell::default();
}

/// Reserva espaço para a página escrever um pedido. Nulo se não couber.
#[unsafe(no_mangle)]
pub extern "C" fn reserve(len: usize) -> *mut u8 {
    match Layout::array::<u8>(len) {
        // SAFETY: o tamanho nunca é zero.
        Ok(layout) if len > 0 => unsafe { alloc(layout) },
        _ => std::ptr::null_mut(),
    }
}

/// Devolve o espaço de uma resposta já lida.
///
/// # Safety
/// `at` e `len` têm de vir de [`ask`], uma vez só.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release(at: *mut u8, len: usize) {
    if let Ok(layout) = Layout::array::<u8>(len) {
        // SAFETY: a caixa de bytes criada em `ask` tem exatamente este tamanho.
        unsafe { dealloc(at, layout) };
    }
}

/// Recebe o pedido e devolve onde está a resposta: endereço na metade alta, tamanho na baixa.
///
/// # Safety
/// `at` tem de vir de [`reserve`] com o mesmo `len`, já preenchido. O espaço passa a ser daqui.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ask(at: *mut u8, len: usize) -> u64 {
    // SAFETY: garantido por quem chama.
    let raw = unsafe { Vec::from_raw_parts(at, len, len) };
    let text = String::from_utf8_lossy(&raw);
    let told = SESSION.with_borrow_mut(|session| session.answer(&text)).into_bytes().into_boxed_slice();
    let len = told.len() as u64;
    (Box::into_raw(told).cast::<u8>() as u64) << 32 | len
}
