import java.io.File
import java.util.Scanner

private val order = "roygbv"
private val sortOrder = "rvbgyo"
private var cursor: Int = 0


fun main() {
	val scanner = Scanner(File("example_2_1.txt"))
	var content = ""

	while (scanner.hasNext())
		content += scanner.next()

	scanner.close()

	content = String(content.toCharArray().sortedBy { c -> sortOrder.indexOf(c) }.toCharArray())


	for (c in content) {
		var currentJump = 0
		while (order[cursor % order.length] != c || currentJump == 0) {
			cursor++
			currentJump++
		}
	}

	println("Cursor finished at: [$cursor]")
}