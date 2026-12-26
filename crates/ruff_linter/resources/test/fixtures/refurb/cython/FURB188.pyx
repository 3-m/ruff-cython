# FURB188: slice-to-remove-prefix-or-suffix

# Python baseline - should fire
filename = "document.txt"
name = filename[:-4] if filename.endswith(".txt") else filename  # FURB188

# Negative case - correct usage
correct = filename.removesuffix(".txt")

# cdef function
cdef str cdef_strip_ext():  # FURB188: cdef function
    f = "image.png"
    return f[:-4] if f.endswith(".png") else f  # FURB188

# cpdef function
cpdef str cpdef_strip_ext():  # FURB188: cpdef function
    data = "file.txt"
    return data[:-4] if data.endswith(".txt") else data  # FURB188

# cdef class with methods
cdef class FileHandler:  # FURB188: cdef class
    cdef str filename
    
    def py_method(self):  # FURB188: method in cdef class
        return self.filename[:-4] if self.filename.endswith(".txt") else self.filename  # FURB188
    
    cdef cdef_method(self):  # FURB188: cdef method
        return self.filename[:-4] if self.filename.endswith(".txt") else self.filename  # FURB188
    
    cpdef cpdef_method(self):  # FURB188: cpdef method
        return self.filename[:-4] if self.filename.endswith(".txt") else self.filename  # FURB188
