# strip-with-multi-characters

# Python: should report
text = "example.txt"
text.strip(".txt")  # B005

# Python: should NOT report
text2 = "example.py"
text2.strip("e")  # OK - single char

# Python: lstrip/rstrip should report
s = "path/to/file.py"
s.lstrip("path/")  # no duplicates
s.rstrip(".py")  # no duplicates

# Python: should NOT report
s2 = "data.csv"
s2.lstrip("d")  # OK - single char
s2.rstrip("csv")  # OK - unique chars


# cdef function: should report
cdef void c_fn():
    cdef str text = "file.txt"
    text.strip(".txt")  # B005
    text.lstrip("file")  # no duplicates
    text.rstrip(".txt")  # B005


# cpdef function: should report
cpdef void cp_fn():
    cdef str text = "file.txt"
    text.strip(".txt")  # B005
    text.lstrip("file")  # no duplicates
    text.rstrip(".txt")  # B005


# cdef function: should NOT report
cdef void c_fn_ok():
    cdef str text = "test"
    text.strip("t")  # OK - single char
    text.lstrip("e")  # OK - single char
    text.rstrip("s")  # OK - single char


# cdef class: should report
cdef class StringProcessor:
    cdef str data
    
    def process(self):
        self.data.strip("..dd")  # B005
        self.data.lstrip("...//")  # B005
        self.data.rstrip("abc.def")  # no duplicates

    def process_ok(self):
        self.data.strip("a")  # OK - single char
        self.data.lstrip("b")  # OK - single char
