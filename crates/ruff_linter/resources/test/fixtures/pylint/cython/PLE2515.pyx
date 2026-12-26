# Test PLE2515: Invalid character zero-width space

# Python string with zero-width space (should fire)
x: str = "hello​world"  # PLE2515

# Cython C string - zero-width space (should fire)
cdef str c_x = "test​value"  # PLE2515

# Cython inside cdef function with C-typed locals
cdef void test_func():
    # Should fire
    cdef str local_str = "data​"  # PLE2515

# Cython inside cpdef function
cpdef str cpdef_func(str arg):
    return "result​"  # PLE2515

# Cython with properly escaped zero-width space (should not fire)
y = "\u200b"  # properly escaped, no diagnostic
cdef str c_y = "test\u200bvalue"

# Inside cdef class
cdef class MyClass:
    cdef str attr
    
    def __cinit__(self):
        self.attr = "attr​"  # PLE2515
