# parse_options: {"mode": "cython"}
cdef extern from *:
    int __stdcall *returns_pointer(int)
    int __stdcall variable
    int (__cdecl *missing_parameters)
