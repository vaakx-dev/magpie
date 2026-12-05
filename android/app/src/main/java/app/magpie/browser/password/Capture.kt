package app.magpie.browser.password

data class Submission(val page: String, val username: String, val password: String)

sealed interface Change {
    val submission: Submission

    data class Save(override val submission: Submission) : Change

    data class Update(val login: Login, override val submission: Submission) : Change
}

fun change(submission: Submission, matches: List<Login>): Change? {
    if (submission.password.isEmpty()) return null
    val known = matches.find { it.username == submission.username } ?: return Change.Save(submission)
    return if (known.password == submission.password) null else Change.Update(known, submission)
}
