# PLE0118: load-before-global-declaration

# Python baseline
def test_load_before_global():
    x = 1  # PLE0118
    global x

# Cython cdef function: function-scope violation
cdef void cdef_test():
    a = 1  # PLE0118
    global a

# Cython cpdef function: function-scope violation
cpdef object cpdef_test():
    b = 2  # PLE0118
    global b
    return None

# Cython cdef class with def method: function-scope violation
cdef class TestClass:
    def method_test(self):
        c = 3  # PLE0118
        global c

# Negative case - correct order
def no_fire_correct_order():
    global z
    z = 3
