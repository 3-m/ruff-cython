# FURB131: delete-full-slice

# Python case
def clear_demo():
    nums = [1, 2, 3]
    del nums[:]  # FURB131

# Cython cdef case
cdef clear_cdef():
    cdef list items = [1, 2, 3]
    del items[:]  # FURB131

# Cython cpdef case
cpdef clear_list():
    items = [1, 2, 3]
    del items[:]  # FURB131

# Cython cdef class case
cdef class ListClearer:
    def clear(self):
        items = [1, 2, 3]
        del items[:]  # FURB131
