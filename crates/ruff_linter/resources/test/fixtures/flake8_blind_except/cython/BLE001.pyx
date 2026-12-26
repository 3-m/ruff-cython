# blind-except in various contexts
def py_fn():
    try:
        x = 1
    except Exception:  # BLE001
        pass

cdef void c_fn():
    try:
        y = 2
    except BaseException:  # BLE001
        pass

cdef class MyClass:
    def method(self):
        try:
            z = 3
        except Exception:  # BLE001
            pass

# cpdef function with blind except
cpdef void cpdef_fn():
    try:
        w = 4
    except Exception:  # BLE001
        pass
