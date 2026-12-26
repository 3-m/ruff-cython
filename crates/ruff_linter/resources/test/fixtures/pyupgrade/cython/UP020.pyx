# UP020: open_alias
# Fires on io.open, should suggest using builtin open

import io

# Python case: should fire
with io.open("file.txt") as f:  # UP020
    pass

# cdef function calling io.open
cdef object cdef_func():
    import io
    with io.open("file1.txt") as f:  # UP020
        pass
    return None

# cpdef function
cpdef object cpdef_func():
    import io
    with io.open("file2.txt") as f:  # UP020
        pass
    return None

# In cdef class
cdef class IOClass:
    cdef method(self):
        import io
        with io.open("file3.txt") as f:  # UP020
            pass
    
    cpdef method2(self):
        import io
        with io.open("file4.txt") as f:  # UP020
            pass
