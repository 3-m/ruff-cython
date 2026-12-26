# Python case - should fire
import os
os.chmod("foo", 644)  # RUF064
os.chmod("bar", 755)  # RUF064

# Cython function - should fire
def cython_function():
    import os
    os.chmod("file.txt", 644)  # RUF064

# Inside cdef function - should fire
cdef void cdef_test():
    import os
    os.chmod("file2.txt", 755)  # RUF064

# Inside cpdef function - should fire
cpdef cython_cdef_test():
    import os
    # This uses a literal decimal permission, should fire
    os.chmod("file3.txt", 755)  # RUF064
    return 0

# Inside cdef class - should fire
cdef class CythonClass:
    def method(self):
        import os
        os.chmod("file4.txt", 644)  # RUF064
