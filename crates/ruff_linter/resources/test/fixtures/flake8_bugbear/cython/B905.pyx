# Python case - should fire
zip("a", "b")  # B905

# Cython case in cpdef function
cpdef void check_zip():
    zip("a", "b")  # B905

# Cython case in cdef function
cdef void check_zip_cdef():
    zip("a", "b")  # B905

# Cython case with C integers
cdef void zip_c_ints():
    cdef int a = 1
    cdef int b = 2
    zip(range(a), range(b))  # B905

# Cython cdef class case
cdef class ZipChecker:
    def check_in_method(self):
        zip("a", "b")  # B905

# OK case with strict parameter
def ok_case():
    zip("a", "b", strict=True)  # OK
