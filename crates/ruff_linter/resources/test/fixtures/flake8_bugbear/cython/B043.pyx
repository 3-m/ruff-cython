class C:
    attr = 1
    
# Should trigger - using string constant
delattr(C, "attr")  # B043

# Ok - using variable
attr_name = "attr"
delattr(C, attr_name)

# Cdef function with delattr
cdef void cdef_del():
    cdef object obj = C
    delattr(obj, "attr")  # B043

# Cpdef function with delattr
cpdef void cpdef_del():
    cdef object obj = C
    delattr(obj, "attr")  # B043

# Cdef class with delattr
cdef class DeleteClass:
    def del_method(self):
        cdef object obj = C
        delattr(obj, "attr")  # B043
