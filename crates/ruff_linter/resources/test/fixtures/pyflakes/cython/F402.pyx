# F402: import-shadowed-by-loop-var
# Python def baseline
import os
import sys

for os in range(3):  # F402
    pass

# cdef function - CAN have untyped local import that gets shadowed
cdef void cdef_shadowed():
    import os
    for os in range(3):  # F402
        pass

# cpdef function - CAN have untyped local import that gets shadowed
cpdef object cpdef_shadowed():
    import sys
    for sys in range(3):  # F402
        pass
    return sys

# cdef class with method - CAN have untyped local import that gets shadowed
cdef class MyClass:
    def method(self):
        import os
        for os in range(3):  # F402
            pass

# Negative case - no shadowing
def no_shadow():
    import os
    for i in range(3):
        pass
    return os
