package members

import (
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"app/models"
)

type StoreMember struct {
	Name  string `json:"name"`
	Email string `json:"email"`
}

func (f *StoreMember) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.Name, rule.Required, rule.Max(255)),
		rule.Field(&f.Email, rule.Required, rule.Email, rule.Max(255)),
	)
}

func Index(r *web.Request) *web.Response {
	list, err := model.Query[models.Member]().OrderByDesc("id").Limit(50).Get(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(list)
}

func Show(r *web.Request) *web.Response {
	member, err := model.Find[models.Member](r, r.PathValue("member"))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(member)
}

func Store(r *web.Request) *web.Response {
	form, err := r.Validate[StoreMember]()
	if err != nil {
		return web.Fail(err)
	}

	member := models.Member{Name: form.Name, Email: form.Email}
	if err := model.Create(r, &member); err != nil {
		return web.Fail(err)
	}

	return web.JSON(member)
}
