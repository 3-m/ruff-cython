# Python case - should fire
pierogi_fillings = ["cabbage", "strawberry"]
dict.fromkeys(pierogi_fillings, [])  # RUF024

# Cython cdef function - should fire
cdef void cdef_fromkeys():
    dict.fromkeys(pierogi_fillings, [])  # RUF024
    dict.fromkeys(pierogi_fillings, {})  # RUF024
    dict.fromkeys(pierogi_fillings, list())  # RUF024

# Cython cpdef function - should fire
cpdef void cpdef_fromkeys():
    dict.fromkeys(pierogi_fillings, [])  # RUF024
    dict.fromkeys(pierogi_fillings, {})  # RUF024

# Cython class method - should fire
cdef class CythonClass:
    def method(self):
        dict.fromkeys(pierogi_fillings, [])  # RUF024
        dict.fromkeys(pierogi_fillings, {})  # RUF024

# Okay - should not fire
dict.fromkeys(pierogi_fillings, None)
dict.fromkeys(pierogi_fillings, 1)
dict.fromkeys(pierogi_fillings, "immutable")
dict.fromkeys(pierogi_fillings, ("tuple", "immutable"))
