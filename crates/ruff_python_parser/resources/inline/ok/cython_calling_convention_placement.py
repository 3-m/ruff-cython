# parse_options: {"mode": "cython"}
cdef extern from *:
    int (__cdecl *handler)(int)
    ctypedef void (__stdcall *callback)(int)
    int __stdcall direct(int)
    int ((__cdecl *nested))(int)
    int (__cdecl &reference)(int)
