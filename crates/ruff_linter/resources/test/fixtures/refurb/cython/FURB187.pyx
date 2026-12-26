# FURB187: list-reverse-copy

# Python baseline
def python_function():
    values = [1, 2, 3]
    values = values[::-1]  # FURB187
    return values

# cdef function
cdef list c_function():
    values = [1, 2, 3]
    values = values[::-1]  # FURB187
    return values

# cpdef function
cpdef list cython_function():
    cdef list values = [1, 2, 3]
    values = values[::-1]  # FURB187
    return values

# cdef class
cdef class ListReverser:
    def reverse_list(self):
        cdef list values = [1, 2, 3]
        values = values[::-1]  # FURB187
        return values

