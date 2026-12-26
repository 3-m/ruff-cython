# F601: multi-value-repeated-key-literal

# Python baseline
x = {"a": 1, "a": 2}  # F601

# cdef function
cdef cdef_f601():
    x = {"a": 1, "a": 2}  # F601

# cpdef function
cpdef cpdef_f601():
    x = {"a": 1, "a": 2}  # F601

# cdef class
cdef class F601Class:
    def py_method(self):
        x = {"a": 1, "a": 2}  # F601

    cdef cdef_method(self):
        x = {"a": 1, "a": 2}  # F601

    cpdef cpdef_method(self):
        x = {"a": 1, "a": 2}  # F601

# Negative case - should not report
y = {"a": 1, "b": 2}
