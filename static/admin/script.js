async function loadUsers() {

    try {

        const response =
            await fetch("/get_all_users");

        const data =
            await response.json();


        if (!response.ok) {

            console.log(data.error);

            return;
        }


        const usersBody =
            document.querySelector("#users-body");

        usersBody.innerHTML = "";


        for (const user of data.users) {

            const row =
                document.createElement("tr");

            let roleText = "";

            if (user.role === "Admin") {

                roleText = "Администратор";

            } else if (user.role === "User") {

                roleText = "Пользователь";

            } else {

                roleText = "Неизвестно";
            }


            row.innerHTML = `

                <td>
                    ${user.id}
                </td>

                <td>
                    ${user.name}
                </td>

                <td>
                    ${user.email}
                </td>

                <td>
                    ${roleText}
                </td>

                <td>

                    <button class="link edit-user">
                        Изменить
                    </button>

                </td>

            `;


            usersBody.appendChild(row);

            const editButton =
                row.querySelector(".edit-user");

            editButton.addEventListener("click", () => {

                openUserEditForm(user);

            });

        }

    } catch (error) {

        console.error(
            "Ошибка загрузки пользователей:",
            error
        );
    }
}



async function loadTasks() {

    try {

        const response =
            await fetch("/get_all_tasks");

        const data =
            await response.json();


        if (!response.ok) {

            console.log(data.error);

            return;
        }


        const tasksBody =
            document.querySelector("#tasks-body");

        tasksBody.innerHTML = "";


        for (const task of data.tasks) {

            const row =
                document.createElement("tr");

            let statusClass = "";
            let statusText = "";


            if (task.status === "Done") {

                statusClass = "done";
                statusText = "Выполнено";

            } else if (task.status === "InProgress") {

                statusClass = "work";
                statusText = "В работе";

            } else if (task.status === "UnDone") {

                statusClass = "wait";
                statusText = "Ожидает";

            } else {

                statusClass = "wait";
                statusText = "Неизвестно";
            }


            row.innerHTML = `

                <td>
                    ${task.id}
                </td>

                <td>
                    ${task.name}
                </td>

                <td>
                    ${task.creator.name}
                </td>

                <td>

                    <span class="status ${statusClass}">
                        ${statusText}
                    </span>

                </td>

                <td>
                    ${task.deadline}
                </td>

                <td>

                    <button class="link edit-task">
                        Изменить
                    </button>

                </td>

            `;


            tasksBody.appendChild(row);

            const editButton =
                row.querySelector(".edit-task");


            editButton.addEventListener("click", () => {

                openEditForm(task);

            });

        }

    } catch (error) {

        console.error(
            "Ошибка загрузки задач:",
            error
        );
    }
}



function openEditForm(task) {

    document.querySelector("#edit-task-id").value =
        task.id;

    document.querySelector("#edit-task-name").value =
        task.name;

    document.querySelector("#edit-task-content").value =
        task.content;

    if (task.status === "Done") {

        document.querySelector("#edit-task-status").value =
            "1";

    } else if (task.status === "UnDone") {

        document.querySelector("#edit-task-status").value =
            "2";

    } else if (task.status === "InProgress") {

        document.querySelector("#edit-task-status").value =
            "3";
    }

    document.querySelector("#edit-task-deadline").value =
        task.deadline;

    document.querySelector("#task-edit-form")
        .classList.add("active");

    document.querySelector("#task-edit-form")
        .scrollIntoView({
            behavior: "smooth"
        });
}



function openUserEditForm(user) {


    document.querySelector("#edit-user-id").value =
        user.id;

    document.querySelector("#edit-user-name").value =
        user.name;

    document.querySelector("#edit-user-email").value =
        user.email;


    if (user.role === "Admin") {
        document.querySelector("#edit-user-role").value = "1";
    } else if (user.role === "User") {
        document.querySelector("#edit-user-role").value = "2";
    }

    document.querySelector("#user-edit-form")
        .classList.add("active");


    document.querySelector("#user-edit-form")
        .scrollIntoView({
            behavior: "smooth"
        });
}

const cancelTaskButton =
    document.querySelector("#cancel-task");


cancelTaskButton.addEventListener("click", () => {

    document.querySelector("#task-edit-form")
        .classList.remove("active");

});

const saveTaskButton =
    document.querySelector("#save-task");


saveTaskButton.addEventListener("click", async () => {

    const id =
        Number(
            document.querySelector("#edit-task-id").value
        );


    const name =
        document.querySelector("#edit-task-name").value;


    const content =
        document.querySelector("#edit-task-content").value;


    const status =
        Number(
            document.querySelector("#edit-task-status").value
        );


    const deadline =
        document.querySelector("#edit-task-deadline").value;


    if (!name || !content || !deadline) {

        alert("Заполни все поля");

        return;
    }


    try {

        const response =
            await fetch("/edit_task", {

                method: "PATCH",

                headers: {
                    "Content-Type": "application/json"
                },

                body: JSON.stringify({

                    id: id,
                    name: name,
                    content: content,
                    status: status,
                    deadline: deadline

                })

            });


        const data =
            await response.json();


        if (!response.ok) {

            alert(
                data.error ||
                "Не удалось изменить задачу"
            );

            return;
        }


        alert("Задача изменена");


        document.querySelector("#task-edit-form")
            .classList.remove("active");


        await loadTasks();

    } catch (error) {

        console.error(
            "Ошибка изменения задачи:",
            error
        );

        alert("Ошибка соединения с сервером");
    }
});

const cancelUserButton =
    document.querySelector("#cancel-user");


cancelUserButton.addEventListener("click", () => {

    document.querySelector("#user-edit-form")
        .classList.remove("active");

});

const saveUserButton =
    document.querySelector("#save-user");


saveUserButton.addEventListener("click", async () => {

    const id =
        Number(
            document.querySelector("#edit-user-id").value
        );


    const name =
        document.querySelector("#edit-user-name").value;


    const email =
        document.querySelector("#edit-user-email").value;


    const role =
        Number(
            document.querySelector("#edit-user-role").value
        );


    if (!name || !email) {

        alert("Заполни все поля");

        return;
    }


    try {

        const response =
            await fetch("/edit_user", {

                method: "PATCH",

                headers: {
                    "Content-Type": "application/json"
                },

                body: JSON.stringify({

                    id: id,
                    name: name,
                    email: email,
                    role: role

                })

            });


        const data =
            await response.json();


        if (!response.ok) {

            alert(
                data.error ||
                "Не удалось изменить пользователя"
            );

            return;
        }


        alert("Пользователь изменён");


        // Скрываем форму

        document.querySelector("#user-edit-form")
            .classList.remove("active");


        // Обновляем таблицу

        await loadUsers();

    } catch (error) {

        console.error(
            "Ошибка изменения пользователя:",
            error
        );

        alert("Ошибка соединения с сервером");
    }
});

loadUsers();
loadTasks();
const logoutButton = document.querySelector("#logout-button");

logoutButton.addEventListener("click", async () => {

    try {

        await fetch("/logout", {
            method: "POST"
        });

        window.location.href = "/log_in";

    } catch (error) {

        console.error(
            "Ошибка выхода:",
            error
        );
    }
});