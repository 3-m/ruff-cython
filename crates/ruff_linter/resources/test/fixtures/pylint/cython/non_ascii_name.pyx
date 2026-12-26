# Non-ASCII name (should fire)
π = 3.14  # PLC2401

café = "hello"  # PLC2401

cdef void кириллица():  # PLC2401
    pass

cpdef void δοκιμή():  # PLC2401
    pass

cdef class 类名:  # PLC2401
    pass
