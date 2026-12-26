# try-except-continue in various contexts

# Python baseline
def py_fn():
    for i in range(5):
        try:
            x = 1
        except Exception:  # S112
            continue

# cdef function
cdef void c_fn():
    for j in range(5):
        try:
            y = 2
        except Exception:  # S112
            continue

# cpdef function
cpdef void cp_fn():
    for w in range(5):
        try:
            z = 99
        except Exception:  # S112
            continue

# cdef class with method
cdef class MyClass:
    def method(self):
        for k in range(5):
            try:
                z = 3
            except Exception:  # S112
                continue

# Negative: except has statement
def ok_fn():
    for i in range(5):
        try:
            pass
        except Exception:
            print("error")
