# Test PLE2512: Invalid character SUB in strings

# Python string with control character SUB (should fire)
x: str = "helloworld"  # PLE2512

# Cython C string - raw SUB character (should fire)
cdef str c_x = "testvalue"  # PLE2512

# Cython inside cdef function with C-typed locals
cdef void test_func():
    # Should fire
    cdef str local_str = "data"  # PLE2512

# Cython inside cpdef function
cpdef str cpdef_func(str arg):
    return "result"  # PLE2512

# Cython with properly escaped SUB (should not fire)
y = "\x1a"  # properly escaped, no diagnostic
cdef str c_y = "test\x1avalue"

# Inside cdef class
cdef class MyClass:
    cdef str attr
    
    def __cinit__(self):
        self.attr = "attr"  # PLE2512
