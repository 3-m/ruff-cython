# Test: RUF027 - missing-fstring-syntax
val = 2

# Should fire - missing f prefix
message = "value is {val}"  # RUF027

# Cython: in cdef function
cdef str format_value_c():
    return "value is {val}"  # RUF027

# Cython: cpdef function
cpdef str format_value_cpdef():
    return "The test value is {val}"  # RUF027

# cdef class method
cdef class StringFormatter:
    def format(self):
        return "value is {val}"  # RUF027

# OK - already an f-string
message_ok = f"value is {val}"

# OK - Cython with f-string
cdef str format_value_c_ok():
    return f"value is {val}"
