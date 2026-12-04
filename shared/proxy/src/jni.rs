use std::{
    ffi::{CStr, CString, c_char, c_void},
    mem, ptr,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, AtomicPtr, Ordering},
    },
};

use libc::{gettid, pid_t};

use super::{
    slots,
    varargs::{self, Arg, Raw},
};

pub type Object = *mut c_void;
pub type Method = *mut c_void;
pub type Field = *mut c_void;

const VERSION: i32 = 0x0001_0006;

const FIND_CLASS: usize = 6;
const EXCEPTION_OCCURRED: usize = 15;
const EXCEPTION_CLEAR: usize = 17;
const PUSH_LOCAL_FRAME: usize = 19;
const POP_LOCAL_FRAME: usize = 20;
const NEW_GLOBAL_REF: usize = 21;
const DELETE_GLOBAL_REF: usize = 22;
const DELETE_LOCAL_REF: usize = 23;
const NEW_OBJECT_A: usize = 30;
const GET_OBJECT_CLASS: usize = 31;
const IS_INSTANCE_OF: usize = 32;
const IS_SAME_OBJECT: usize = 24;
const GET_METHOD_ID: usize = 33;
pub const CALL_OBJECT_METHOD_V: usize = 35;
const CALL_OBJECT_METHOD_A: usize = 36;
pub const CALL_BOOLEAN_METHOD_V: usize = 38;
const CALL_BOOLEAN_METHOD_A: usize = 39;
pub const CALL_INT_METHOD_V: usize = 50;
const CALL_INT_METHOD_A: usize = 51;
pub const CALL_VOID_METHOD_V: usize = 62;
const CALL_VOID_METHOD_A: usize = 63;
const GET_FIELD_ID: usize = 94;
const GET_OBJECT_FIELD: usize = 95;
const GET_INT_FIELD: usize = 100;
const GET_STATIC_METHOD_ID: usize = 113;
const CALL_STATIC_OBJECT_METHOD_A: usize = 116;
const NEW_STRING_UTF: usize = 167;
const GET_STRING_UTF_CHARS: usize = 169;
const RELEASE_STRING_UTF_CHARS: usize = 170;
const GET_ARRAY_LENGTH: usize = 171;
const GET_OBJECT_ARRAY_ELEMENT: usize = 173;
const NEW_BYTE_ARRAY: usize = 176;
const GET_BYTE_ARRAY_REGION: usize = 200;
const SET_BYTE_ARRAY_REGION: usize = 208;
const REGISTER_NATIVES: usize = 215;
const EXCEPTION_CHECK: usize = 228;
const GET_DIRECT_BUFFER_ADDRESS: usize = 230;
const GET_DIRECT_BUFFER_CAPACITY: usize = 231;

const ATTACH_CURRENT_THREAD: usize = 4;
const DETACH_CURRENT_THREAD: usize = 5;
const GET_ENV: usize = 6;

static THROWN: Mutex<Vec<(pid_t, String)>> = Mutex::new(Vec::new());
static KEPT: AtomicBool = AtomicBool::new(false);

#[repr(C)]
#[derive(Clone, Copy)]
pub union Value {
    pub object: Object,
    pub int: i32,
}

#[derive(Clone, Copy)]
pub struct Shared(pub *mut c_void);

#[repr(C)]
struct NativeMethod {
    name: *const c_char,
    signature: *const c_char,
    function: *const c_void,
}

unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

#[derive(Clone, Copy)]
pub struct Env(*mut *const *const c_void);

#[allow(clippy::not_unsafe_ptr_arg_deref)]
impl Env {
    pub fn new(raw: *mut c_void) -> Self {
        Self(raw.cast())
    }

    pub fn raw(self) -> *mut c_void {
        self.0.cast()
    }

    pub fn table(self) -> *const *const c_void {
        unsafe { *self.0 }
    }

    unsafe fn function<F: Copy>(self, slot: usize) -> F {
        unsafe { mem::transmute_copy::<*const c_void, F>(&*self.table().add(slot)) }
    }

    pub fn swap(self, index: usize, ours: *const c_void, original: &AtomicPtr<c_void>) -> bool {
        let slot = unsafe { self.table().add(index) }.cast_mut();
        let current = unsafe { slot.read() };

        if current == ours {
            return true;
        }

        original.store(current.cast_mut(), Ordering::Release);
        slots::write(slot, ours)
    }

    pub fn find_class(self, name: &CStr) -> Option<Object> {
        let find: unsafe extern "C" fn(*mut c_void, *const c_char) -> Object = unsafe { self.function(FIND_CLASS) };
        self.checked(unsafe { find(self.raw(), name.as_ptr()) })
    }

    pub fn same(self, a: Object, b: Object) -> bool {
        let same: unsafe extern "C" fn(*mut c_void, Object, Object) -> u8 = unsafe { self.function(IS_SAME_OBJECT) };
        unsafe { same(self.raw(), a, b) != 0 }
    }

    pub fn class_of(self, object: Object) -> Option<Object> {
        let get: unsafe extern "C" fn(*mut c_void, Object) -> Object = unsafe { self.function(GET_OBJECT_CLASS) };
        self.checked(unsafe { get(self.raw(), object) })
    }

    pub fn method(self, class: Object, name: &CStr, signature: &CStr) -> Option<Method> {
        let get: unsafe extern "C" fn(*mut c_void, Object, *const c_char, *const c_char) -> Method = unsafe { self.function(GET_METHOD_ID) };
        self.checked(unsafe { get(self.raw(), class, name.as_ptr(), signature.as_ptr()) })
    }

    pub fn static_method(self, class: Object, name: &CStr, signature: &CStr) -> Option<Method> {
        let get: unsafe extern "C" fn(*mut c_void, Object, *const c_char, *const c_char) -> Method = unsafe { self.function(GET_STATIC_METHOD_ID) };
        self.checked(unsafe { get(self.raw(), class, name.as_ptr(), signature.as_ptr()) })
    }

    pub fn global(self, object: Object) -> Option<Shared> {
        let new: unsafe extern "C" fn(*mut c_void, Object) -> Object = unsafe { self.function(NEW_GLOBAL_REF) };
        self.checked(unsafe { new(self.raw(), object) }).map(Shared)
    }

    pub fn delete_global(self, object: Object) {
        if !object.is_null() {
            let delete: unsafe extern "C" fn(*mut c_void, Object) = unsafe { self.function(DELETE_GLOBAL_REF) };
            unsafe { delete(self.raw(), object) };
        }
    }

    pub fn is_instance(self, object: Object, class: Object) -> bool {
        let check: unsafe extern "C" fn(*mut c_void, Object, Object) -> u8 = unsafe { self.function(IS_INSTANCE_OF) };
        !object.is_null() && unsafe { check(self.raw(), object, class) } != 0
    }

    pub fn field(self, class: Object, name: &CStr, signature: &CStr) -> Option<Field> {
        let get: unsafe extern "C" fn(*mut c_void, Object, *const c_char, *const c_char) -> Field = unsafe { self.function(GET_FIELD_ID) };
        self.checked(unsafe { get(self.raw(), class, name.as_ptr(), signature.as_ptr()) })
    }

    pub fn object_field(self, object: Object, field: Field) -> Option<Object> {
        let get: unsafe extern "C" fn(*mut c_void, Object, Field) -> Object = unsafe { self.function(GET_OBJECT_FIELD) };
        self.checked(unsafe { get(self.raw(), object, field) })
    }

    pub fn int_field(self, object: Object, field: Field) -> i32 {
        let get: unsafe extern "C" fn(*mut c_void, Object, Field) -> i32 = unsafe { self.function(GET_INT_FIELD) };
        unsafe { get(self.raw(), object, field) }
    }

    pub fn delete_local(self, object: Object) {
        if !object.is_null() {
            let delete: unsafe extern "C" fn(*mut c_void, Object) = unsafe { self.function(DELETE_LOCAL_REF) };
            unsafe { delete(self.raw(), object) };
        }
    }

    pub fn push_frame(self, capacity: i32) -> bool {
        let push: unsafe extern "C" fn(*mut c_void, i32) -> i32 = unsafe { self.function(PUSH_LOCAL_FRAME) };
        unsafe { push(self.raw(), capacity) == 0 }
    }

    pub fn pop_frame(self) {
        let pop: unsafe extern "C" fn(*mut c_void, Object) -> Object = unsafe { self.function(POP_LOCAL_FRAME) };
        unsafe { pop(self.raw(), ptr::null_mut()) };
    }

    pub fn string(self, text: &str) -> Object {
        let new: unsafe extern "C" fn(*mut c_void, *const c_char) -> Object = unsafe { self.function(NEW_STRING_UTF) };

        CString::new(text).map_or(ptr::null_mut(), |text| self.checked(unsafe { new(self.raw(), text.as_ptr()) }).unwrap_or(ptr::null_mut()))
    }

    pub fn read_string(self, string: Object) -> Option<String> {
        if string.is_null() {
            return None;
        }

        let get: unsafe extern "C" fn(*mut c_void, Object, *mut u8) -> *const c_char = unsafe { self.function(GET_STRING_UTF_CHARS) };
        let release: unsafe extern "C" fn(*mut c_void, Object, *const c_char) = unsafe { self.function(RELEASE_STRING_UTF_CHARS) };
        let chars = unsafe { get(self.raw(), string, ptr::null_mut()) };

        if chars.is_null() {
            self.clear_exception();
            return None;
        }

        let text = unsafe { CStr::from_ptr(chars) }.to_string_lossy().into_owned();
        unsafe { release(self.raw(), string, chars) };
        Some(text)
    }

    pub fn new_object(self, class: Object, constructor: Method, args: &[Value]) -> Option<Object> {
        let new: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> Object = unsafe { self.function(NEW_OBJECT_A) };
        self.checked(unsafe { new(self.raw(), class, constructor, args.as_ptr()) })
    }

    pub fn new_byte_array(self, len: i32) -> Option<Object> {
        let new: unsafe extern "C" fn(*mut c_void, i32) -> Object = unsafe { self.function(NEW_BYTE_ARRAY) };
        self.checked(unsafe { new(self.raw(), len) })
    }

    pub fn read_bytes(self, array: Object, out: &mut [u8]) -> bool {
        let Ok(len) = i32::try_from(out.len()) else {
            return false;
        };
        let get: unsafe extern "C" fn(*mut c_void, Object, i32, i32, *mut u8) = unsafe { self.function(GET_BYTE_ARRAY_REGION) };
        unsafe { get(self.raw(), array, 0, len, out.as_mut_ptr()) };
        !self.clear_exception()
    }

    pub fn write_bytes(self, array: Object, bytes: &[u8]) -> bool {
        let Ok(len) = i32::try_from(bytes.len()) else {
            return false;
        };
        let set: unsafe extern "C" fn(*mut c_void, Object, i32, i32, *const u8) = unsafe { self.function(SET_BYTE_ARRAY_REGION) };
        unsafe { set(self.raw(), array, 0, len, bytes.as_ptr()) };
        !self.clear_exception()
    }

    pub(crate) fn array_length(self, array: Object) -> i32 {
        let length: unsafe extern "C" fn(*mut c_void, Object) -> i32 = unsafe { self.function(GET_ARRAY_LENGTH) };
        unsafe { length(self.raw(), array) }
    }

    pub(crate) fn array_element(self, array: Object, index: i32) -> Option<Object> {
        let get: unsafe extern "C" fn(*mut c_void, Object, i32) -> Object = unsafe { self.function(GET_OBJECT_ARRAY_ELEMENT) };
        self.checked(unsafe { get(self.raw(), array, index) })
    }

    pub(crate) fn register_native(self, class: Object, name: &CStr, signature: &CStr, function: *const c_void) -> bool {
        let register: unsafe extern "C" fn(*mut c_void, Object, *const NativeMethod, i32) -> i32 = unsafe { self.function(REGISTER_NATIVES) };
        let method = NativeMethod { name: name.as_ptr(), signature: signature.as_ptr(), function };
        let status = unsafe { register(self.raw(), class, &raw const method, 1) };
        let thrown = self.clear_exception();
        status == 0 && !thrown
    }

    pub fn call_object(self, object: Object, method: Method, args: &[Value]) -> Option<Object> {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> Object = unsafe { self.function(CALL_OBJECT_METHOD_A) };
        self.checked(unsafe { call(self.raw(), object, method, args.as_ptr()) })
    }

    pub fn call_int(self, object: Object, method: Method, args: &[Value]) -> Option<i32> {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> i32 = unsafe { self.function(CALL_INT_METHOD_A) };
        let value = unsafe { call(self.raw(), object, method, args.as_ptr()) };
        (!self.clear_exception()).then_some(value)
    }

    pub fn call_boolean(self, object: Object, method: Method, args: &[Value]) -> Option<u8> {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> u8 = unsafe { self.function(CALL_BOOLEAN_METHOD_A) };
        let value = unsafe { call(self.raw(), object, method, args.as_ptr()) };
        (!self.clear_exception()).then_some(value)
    }

    pub fn call_void(self, object: Object, method: Method, args: &[Value]) -> bool {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) = unsafe { self.function(CALL_VOID_METHOD_A) };
        unsafe { call(self.raw(), object, method, args.as_ptr()) };
        !self.clear_exception()
    }

    pub fn call_void_v(self, object: Object, method: Method, args: &[Arg]) -> bool {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, Raw) = unsafe { self.function(CALL_VOID_METHOD_V) };
        varargs::list(args, |list| unsafe { call(self.raw(), object, method, list) });
        !self.clear_exception()
    }

    pub fn call_static_object(self, class: Object, method: Method, args: &[Value]) -> Option<Object> {
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> Object = unsafe { self.function(CALL_STATIC_OBJECT_METHOD_A) };
        self.checked(unsafe { call(self.raw(), class, method, args.as_ptr()) })
    }

    pub fn buffer(self, buffer: Object) -> Option<(*mut u8, usize)> {
        if buffer.is_null() {
            return None;
        }

        let address: unsafe extern "C" fn(*mut c_void, Object) -> *mut c_void = unsafe { self.function(GET_DIRECT_BUFFER_ADDRESS) };
        let capacity: unsafe extern "C" fn(*mut c_void, Object) -> i64 = unsafe { self.function(GET_DIRECT_BUFFER_CAPACITY) };
        let start = unsafe { address(self.raw(), buffer) };
        let len = usize::try_from(unsafe { capacity(self.raw(), buffer) }).ok()?;

        (!start.is_null()).then_some((start.cast(), len))
    }

    pub fn clear_exception(self) -> bool {
        let check: unsafe extern "C" fn(*mut c_void) -> u8 = unsafe { self.function(EXCEPTION_CHECK) };
        let thrown = unsafe { check(self.raw()) } != 0;
        let text = thrown.then(|| self.describe());

        if text.is_some() || KEPT.load(Ordering::Acquire) {
            let thread = unsafe { gettid() };
            let mut kept = THROWN.lock().unwrap_or_else(PoisonError::into_inner);
            kept.retain(|(owner, _)| *owner != thread);
            if let Some(text) = text {
                kept.push((thread, text));
            }
            KEPT.store(!kept.is_empty(), Ordering::Release);
        }

        thrown
    }

    pub fn failure(self) -> Option<String> {
        let thread = unsafe { gettid() };
        let mut kept = THROWN.lock().unwrap_or_else(PoisonError::into_inner);
        let text = kept.iter().position(|(owner, _)| *owner == thread).map(|at| kept.swap_remove(at).1);
        KEPT.store(!kept.is_empty(), Ordering::Release);
        text
    }

    fn describe(self) -> String {
        let occurred: unsafe extern "C" fn(*mut c_void) -> Object = unsafe { self.function(EXCEPTION_OCCURRED) };
        let throwable = unsafe { occurred(self.raw()) };
        self.quiet();

        let text = (!throwable.is_null()).then(|| self.text_of(throwable)).flatten();
        self.delete_local(throwable);
        text.unwrap_or_else(|| String::from("a Java exception whose text could not be read"))
    }

    fn text_of(self, throwable: Object) -> Option<String> {
        let get_class: unsafe extern "C" fn(*mut c_void, Object) -> Object = unsafe { self.function(GET_OBJECT_CLASS) };
        let get_method: unsafe extern "C" fn(*mut c_void, Object, *const c_char, *const c_char) -> Method = unsafe { self.function(GET_METHOD_ID) };
        let call: unsafe extern "C" fn(*mut c_void, Object, Method, *const Value) -> Object = unsafe { self.function(CALL_OBJECT_METHOD_A) };
        let get_chars: unsafe extern "C" fn(*mut c_void, Object, *mut u8) -> *const c_char = unsafe { self.function(GET_STRING_UTF_CHARS) };
        let release: unsafe extern "C" fn(*mut c_void, Object, *const c_char) = unsafe { self.function(RELEASE_STRING_UTF_CHARS) };

        let class = unsafe { get_class(self.raw(), throwable) };
        if self.quiet() || class.is_null() {
            return None;
        }

        let method = unsafe { get_method(self.raw(), class, c"toString".as_ptr(), c"()Ljava/lang/String;".as_ptr()) };
        self.delete_local(class);
        if self.quiet() || method.is_null() {
            return None;
        }

        let string = unsafe { call(self.raw(), throwable, method, [].as_ptr()) };
        if self.quiet() || string.is_null() {
            return None;
        }

        let chars = unsafe { get_chars(self.raw(), string, ptr::null_mut()) };
        let text = (!self.quiet() && !chars.is_null()).then(|| {
            let text = unsafe { CStr::from_ptr(chars) }.to_string_lossy().into_owned();
            unsafe { release(self.raw(), string, chars) };
            text
        });
        self.delete_local(string);
        text
    }

    fn quiet(self) -> bool {
        let check: unsafe extern "C" fn(*mut c_void) -> u8 = unsafe { self.function(EXCEPTION_CHECK) };
        let clear: unsafe extern "C" fn(*mut c_void) = unsafe { self.function(EXCEPTION_CLEAR) };
        let thrown = unsafe { check(self.raw()) } != 0;

        if thrown {
            unsafe { clear(self.raw()) };
        }

        thrown
    }

    fn checked(self, value: *mut c_void) -> Option<*mut c_void> {
        (!self.clear_exception() && !value.is_null()).then_some(value)
    }
}

#[derive(Clone, Copy)]
pub struct Vm(*mut *const *const c_void);

unsafe impl Send for Vm {}
unsafe impl Sync for Vm {}

impl Vm {
    pub fn new(raw: *mut c_void) -> Self {
        Self(raw.cast())
    }

    unsafe fn function<F: Copy>(self, slot: usize) -> F {
        unsafe { mem::transmute_copy::<*const c_void, F>(&*(*self.0).add(slot)) }
    }

    pub fn env(self) -> Option<Env> {
        let get: unsafe extern "C" fn(*mut c_void, *mut *mut c_void, i32) -> i32 = unsafe { self.function(GET_ENV) };
        let mut env = ptr::null_mut();

        (unsafe { get(self.0.cast(), &raw mut env, VERSION) } == 0 && !env.is_null()).then(|| Env::new(env))
    }

    pub fn attach(self) -> Option<Env> {
        let attach: unsafe extern "C" fn(*mut c_void, *mut *mut c_void, *mut c_void) -> i32 = unsafe { self.function(ATTACH_CURRENT_THREAD) };
        let mut env = ptr::null_mut();

        (unsafe { attach(self.0.cast(), &raw mut env, ptr::null_mut()) } == 0 && !env.is_null()).then(|| Env::new(env))
    }

    pub fn detach(self) {
        let detach: unsafe extern "C" fn(*mut c_void) -> i32 = unsafe { self.function(DETACH_CURRENT_THREAD) };
        unsafe { detach(self.0.cast()) };
    }
}
