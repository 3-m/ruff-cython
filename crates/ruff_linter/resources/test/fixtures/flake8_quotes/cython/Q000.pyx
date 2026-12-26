# Q000: bad-quotes-inline-string
# By default, flake8-quotes prefers double quotes for inline strings

# Python baseline - bad quote (single when double expected)
x = 'single quoted'  # Q000
y = "double quoted"  # Correct

# cdef function
cdef int c_func():
    msg = 'single quoted message'  # Q000
    return 0

# cpdef function
cpdef int cp_func():
    msg = 'single quoted in cpdef'  # Q000
    return 0

# cdef class
cdef class CythonClass:
    def method(self):
        # def method in cdef class
        msg = 'single quoted'  # Q000
        return msg
    
    cdef str c_method(self):
        # cdef method in cdef class
        return 'single quoted'  # Q000
