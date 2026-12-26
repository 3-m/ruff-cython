from pathlib import Path

# Invalid suffix usage (should fire)
p = Path("file.txt")
result = p.with_suffix("py")  # PTH210

# In a cdef function - fires
cdef void path_test():
    p = Path("document.pdf")
    renamed = p.with_suffix("doc")  # PTH210

# In a cpdef function
cpdef object test_suffix_cpdef(str name):
    p = Path(name)
    return p.with_suffix("txt")  # PTH210

# In a cdef class - fires
cdef class PathProcessor:
    def process(self):
        p = Path("archive.zip")
        new_path = p.with_suffix("zip")  # PTH210
        return new_path

# Valid suffix (should not fire)
valid = Path("test").with_suffix(".py")
