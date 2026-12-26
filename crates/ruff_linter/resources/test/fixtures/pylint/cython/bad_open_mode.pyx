# PLW1501: bad-open-mode

# Should fire: invalid mode "rwx"
with open("file", "rwx") as f:  # PLW1501
    content = f.read()

# Should fire: invalid mode "w+b+t"
with open("file", "w+b+t") as f:  # PLW1501
    pass

# Valid: correct mode "r"
with open("file", "r") as f:
    pass

# Valid: correct mode "w"
with open("file", "w") as f:
    pass

# Valid: correct mode "rb"
with open("file", "rb") as f:
    pass

# Cython case: def function
def cython_file_ops():
    # Should fire: invalid mode
    with open("cython_file", "rwx") as f:  # PLW1501
        pass

    # Valid: correct mode
    with open("cython_file", "r") as f:
        pass

# Cython case: cdef function
cdef void cython_cdef_file_ops():
    # Should fire: invalid mode in cdef context
    with open("cdef_file", "xyz") as f:  # PLW1501
        pass
    
    # Valid: correct mode
    with open("cdef_file", "r") as f:
        pass

# Cython case: cpdef function
cpdef void cython_cpdef_file_ops():
    # Should fire: invalid mode in cpdef context
    with open("cpdef_file", "abc") as f:  # PLW1501
        pass
    
    # Valid: correct mode
    with open("cpdef_file", "w") as f:
        pass

# Cython case: cdef class method
cdef class FileHandler:
    def open_file_def(self):
        with open("file1", "bad") as f:  # PLW1501
            pass
    
    cpdef void open_file_cpdef(self):
        with open("file2", "invalid") as f:  # PLW1501
            pass
