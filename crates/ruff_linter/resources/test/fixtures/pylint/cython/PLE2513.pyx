# Test PLE2513: Invalid character ESC in strings

# Python string with control character ESC (should fire)
x: str = "helloworld"  # PLE2513

# Cython C string - raw ESC character (should fire)
cdef str c_x = "testvalue"  # PLE2513

# Cython inside cdef function with C-typed locals
cdef void test_func():
    # Should fire
    cdef str local_str = "data"  # PLE2513

# Cython inside cpdef function
cpdef str cpdef_func(str arg):
    return "result"  # PLE2513

# Cython with properly escaped ESC (should not fire)
y = "\x1b"  # properly escaped, no diagnostic
cdef str c_y = "test\x1bvalue"

# Inside cdef class
cdef class MyClass:
    cdef str attr
    
    def __cinit__(self):
        self.attr = "attr"  # PLE2513
