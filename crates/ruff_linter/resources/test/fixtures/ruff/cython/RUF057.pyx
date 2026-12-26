a = round(1, 0)  # RUF057

# cdef function
cdef object cdef_round():
    x = round(5, 0)  # RUF057
    return x

# cpdef function
cpdef object cpdef_round():
    return round(10, 0)  # RUF057

# cdef class
cdef class RoundClass:
    def process(self):
        return round(3, 0)  # RUF057
