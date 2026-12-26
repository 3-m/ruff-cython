# Python constants compared - should fire
foo = 1 == 1  # PLR0133
bar = "hello" == "hello"  # PLR0133
baz = True is True  # PLR0133

# Different constants compared - should fire
x = 1 < 2  # PLR0133
y = "a" == "b"  # PLR0133

# Non-constants - should not fire
def get_value():
    return 1

result = get_value() == 1
value = x + 1 == 2

# In Cython C context
cdef int c_func():
    cdef int a = 1
    cdef int b = 1
    # C-level comparison - this should fire (same as Python)
    if a == b:
        return 1
    
    # Python constant comparison in C function - should fire
    c = (1 == 1)  # PLR0133
    return 0

cdef class MyClass:
    cdef int value
    
    def python_method(self):
        # Python constant comparison inside cdef class - should fire
        return (True == True)  # PLR0133

# Cython: cpdef function
cpdef int cpdef_const_compare(int x):
    # Constant comparison - should fire
    if 1 == 1:  # PLR0133
        return x
    # Non-constant comparison - should not fire
    return x + 1
