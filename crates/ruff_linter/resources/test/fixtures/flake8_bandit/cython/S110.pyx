# try-except-pass in various contexts

# Python baseline
def py_fn():
    try:
        x = 1
    except Exception:  # S110
        pass

# cdef function
cdef void c_fn():
    try:
        y = 2
    except Exception:  # S110
        pass

# cpdef function
cpdef void cp_fn():
    try:
        w = 99
    except Exception:  # S110
        pass

# cdef class with method
cdef class MyClass:
    def method(self):
        try:
            z = 3
        except Exception:  # S110
            pass

# Negative: except has statement
def ok_fn():
    try:
        pass
    except Exception:
        print("error")
