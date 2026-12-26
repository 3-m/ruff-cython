# Test PLR1722: Sys exit alias

# Python with exit() (should fire)
if True:
    exit()  # PLR1722

# Python with quit() (should fire)
if True:
    quit()  # PLR1722

# Cython cpdef with exit() (should fire)
cpdef void py_exit():
    if True:
        exit()  # PLR1722

# Cython cdef function with exit (should fire)
cdef void cdef_with_exit():
    exit()  # PLR1722

# Cython with exit in cpdef (should fire)
cpdef void cpdef_with_exit():
    if __name__ == "__main__":
        exit()  # PLR1722

# Cython with quit in cpdef (should fire)
cpdef void cpdef_with_quit():
    if __name__ == "__main__":
        quit()  # PLR1722

# Correct usage with sys.exit (should not fire)
import sys

if __name__ == "__main__":
    sys.exit()

# Correct - inside cdef class method (Python method)
cdef class MyClass:
    def close_app(self):
        if __name__ == "__main__":
            exit()  # PLR1722
    
    cpdef void cpdef_close(self):
        if True:
            exit()  # PLR1722

# Cdef version with exit
cdef cdef_exit_call():
    exit()  # PLR1722

# Cpdef version with quit
cpdef cpdef_quit_call():
    quit()  # PLR1722

# Cdef class version
cdef class ExitClass:
    def exit_method(self):
        exit()  # PLR1722
