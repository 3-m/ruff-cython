# Test PLR0124: Comparison with itself

# Python case - name compared with itself (should fire)
foo = 5
result = foo == foo  # PLR0124

# Cython case - C-typed variable compared with itself (should fire)
cdef int c_value = 10
cdef bint c_result = c_value == c_value  # PLR0124

# Cython inside cdef function
cdef void test_comparison():
    cdef int x = 5
    cdef bint flag = x == x  # PLR0124

# Cython inside cpdef function  
cpdef bint cpdef_comparison(int val):
    return val == val  # PLR0124

# Function call case - should fire
x = 100
result2 = id(x) == id(x)  # PLR0124

# Cython with call on C types
cdef int get_value():
    return 42
    
# Different variables - should not fire
y = 10
z = 20
result3 = y == z

# Inside cdef class - should fire with names
cdef class MyClass:
    cdef int value
    
    def compare_names(self):
        cdef int x = 5
        return x == x  # PLR0124
