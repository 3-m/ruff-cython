# Test PLW0127: self-assigning-variable

# Plain Python: variable assigned to itself
x = 5
x = x  # PLW0127

# Cython: in cdef function
cdef check_self_assign():
    cdef int a = 10
    a = a  # PLW0127
    return a

# Cython: in cpdef function
cpdef check_self_cpdef():
    b = 20
    b = b  # PLW0127
    return b

# Cython: in cdef class method - use a simple local variable
cdef class MyClass:
    def reset(self):
        val = 5
        val = val  # PLW0127
        return val

# Negative: different variables
y = 1
y = x
