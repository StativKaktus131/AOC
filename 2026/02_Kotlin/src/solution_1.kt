import java.io.File
import java.util.Scanner

private val order = "roygbv"
private var cursor: Int = 0


fun main() {
	val scanner = Scanner(File("input.txt"))
	var content = ""

	while (scanner.hasNext())
		content += scanner.next()

	scanner.close()

	for (c in content) {
		var currentJump = 0
		while (order[cursor % order.length] != c || currentJump == 0) {
			cursor++
			currentJump++
		}
	}

	println("Cursor finished at: [$cursor]")
}