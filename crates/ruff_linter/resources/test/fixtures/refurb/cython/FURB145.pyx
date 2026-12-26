# FURB145: slice-copy

# Python case: slice copy pattern
def copy_demo():
    original = [1, 2, 3]
    copy1 = original[:]  # FURB145

# Cython cdef case
cdef copy_cdef():
    cdef list original = [1, 2, 3]
    cdef list copy1 = original[:]  # FURB145
    return copy1

# Cython cpdef case
cpdef copy_list():
    data = [1, 2, 3]
    return data[:]  # FURB145

# Cython cdef class case
cdef class ListCopier:
    def copy_data(self):
        data = [1, 2, 3]
        return data[:]  # FURB145
