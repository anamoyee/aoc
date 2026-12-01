import inspect
import pathlib as p

ROOT = p.Path(__file__).parent.parent.parent


def _js_parseInt(s):
	num = ""
	for ch in s.strip():
		if ch.isdigit():
			num += ch
		else:
			break
	return int(num) if num else None  # or return 0, depends on what you want


def aoc_input():
	caller_frame = inspect.stack()[1]
	filename = caller_frame.filename

	n = _js_parseInt(p.Path(filename).stem)

	return (ROOT.parent / "inputs" / f"{n}.txt").read_text().strip()
