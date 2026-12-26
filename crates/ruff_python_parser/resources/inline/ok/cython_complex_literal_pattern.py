# parse_options: {"mode": "cython", "target-version": "3.15"}
match x:
    case 0.25 - +1.75j: pass
    case 0.25 + +1.75j: pass
    case +0.25 - +1.75j: pass
    case 0.25 - 1.75j: pass
