int(len([]))  # RUF046
int(id())  # RUF046
int(ord("a"))  # RUF046

# OK
int(1.5)
int("42")
len([])

x = 1

# cdef function
cdef int cdef_int():
    return int(len([]))  # RUF046

# cpdef function
cpdef int cpdef_int():
    return int(id())  # RUF046

# cdef class
cdef class IntClass:
    def get_int(self):
        x = int(len([]))  # RUF046
        return x
